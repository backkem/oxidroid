//! A phone's file system, out of the image that Android's own project makes for a virtual phone.
//!
//! The image is a zip. In it is `super.img`, a disk with the partitions of Android: their files are read from there one by one,
//! those of `data/set.txt`, and written into a tar with their owners, modes and SELinux labels. No tool of Linux or of
//! Android's is needed for it, and no rights of an administrator.

mod disk;
mod own;
mod pieces;
mod tar;
mod zip;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::Path;
use std::rc::Rc;

use sha2::{Digest, Sha256};
use wasmshim_linux_erofs::{Erofs, Inode, Kind};

use crate::error::Error;
use pieces::Pieces;
use tar::Head;

/// The image that was tried: its name, its size and its SHA-256. [`docs/test-ground-licences.md`] says where it is from.
pub(crate) const TRIED: (&str, u64, &str) = (
    "aosp_cf_arm64_only_phone-img-17174557.zip",
    1_314_229_765,
    "2e28335423abb020bba47a8c2f3836e59151e7dd0e56a727b58c4680f0e1c538",
);

/// What of an image the phone is made of.
const SET: &str = include_str!("../../data/set.txt");
/// The partitions, by where they are on the phone. Whatever is in none of the others is in the first.
const PARTITIONS: [&str; 5] = ["system", "system_ext", "product", "vendor", "odm"];
/// The program that starts Android, on the phone.
pub(crate) const FIRST: &str = "first-stage";

/// What came of an image.
#[derive(Clone, Debug)]
pub(crate) struct Made {
    /// How many files the phone has.
    pub(crate) files: usize,
    /// What the list names and the image has not.
    pub(crate) missing: Vec<String>,
    /// The SHA-256 of the tar.
    pub(crate) sum: String,
}

/// The SHA-256 of a file.
pub(crate) fn sum(path: &Path) -> Result<String, Error> {
    let bad = Error::with(path);
    let mut file = File::open(path).map_err(&bad)?;
    let mut all = Summed::new(std::io::sink());
    std::io::copy(&mut file, &mut all).map_err(bad)?;
    Ok(all.sum())
}

/// Makes the phone's tar at `to` out of the image `zip`, with `first` as the program that starts it. What `super.img` is
/// unpacked to for a while is `scratch`.
pub(crate) fn make(zip: &Path, first: &[u8], scratch: &Path, to: &Path) -> Result<Made, Error> {
    let bad = Error::with(zip);
    let mut file = File::open(zip).map_err(&bad)?;
    let entry = zip::find(&mut file, "super.img").map_err(&bad)?;
    if entry.stored {
        return write(file, entry.at, entry.size, first, to);
    }
    let bad = Error::with(scratch);
    let made = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(scratch);
    let mut unpacked = made.map_err(&bad)?;
    let done = entry
        .unpack(&mut file, &mut unpacked)
        .map_err(Error::with(zip))
        .and_then(|()| write(unpacked, 0, entry.size, first, to));
    std::fs::remove_file(scratch).map_err(bad)?;
    done
}

/// The same out of the `size` bytes of `file` from `at` on, which are `super.img`.
fn write(
    file: impl Read + Seek,
    at: u64,
    size: u64,
    first: &[u8],
    to: &Path,
) -> Result<Made, Error> {
    let image = |why: &str| Error::new(format!("super.img: {why}"));
    let disk = disk::whole(Rc::new(RefCell::new(file)), at, size).map_err(image)?;
    let mut partitions = Vec::new();
    for name in PARTITIONS {
        // A phone with two sets of them, one to run and one to update, has the first one's here.
        let names = [name, &format!("{name}_a")];
        let one = disk::partition(&disk, &names).map_err(image)?;
        let one = one.ok_or_else(|| image(&format!("it has no partition {name}")))?;
        let one = Erofs::open(one).map_err(|e| image(&format!("{name}: {e:?}")))?;
        partitions.push((name, one));
    }
    let phone = Phone { partitions };
    let (files, missing) = phone.pick(SET, first)?;
    let bad = Error::with(to);
    let out = File::create(to).map_err(&bad)?;
    let mut out = Summed::new(BufWriter::with_capacity(1 << 20, out));
    phone.pack(&files, &mut out)?;
    out.flush().map_err(bad)?;
    Ok(Made {
        files: files.len(),
        missing,
        sum: out.sum(),
    })
}

/// The partitions of an image.
struct Phone<F> {
    partitions: Vec<(&'static str, Erofs<Pieces<F>>)>,
}

/// Where a file's bytes are.
#[derive(Clone, Debug)]
enum Bytes {
    /// In a partition, by its place among them and the file's number there.
    There(usize, u32),
    Ours(Vec<u8>),
}

/// The phone's files, by their names without the `/` before them: a directory comes before what is in it.
type Files = BTreeMap<String, (Head, Bytes)>;

impl<F: Read + Seek> Phone<F> {
    /// The files that `set` names, with the directories they are in, and ours; and the names of `set` that the image has not.
    fn pick(&self, set: &str, first: &[u8]) -> Result<(Files, Vec<String>), Error> {
        let (mut files, mut missing) = (Files::new(), Vec::new());
        for line in set.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix("= /") {
                self.above(&format!("{name}/"), &mut files)?;
                continue;
            }
            let name = line.trim_matches('/');
            let Some((partition, inode)) = self.find(name)? else {
                missing.push(line.to_owned());
                continue;
            };
            if line.ends_with('/') != (inode.kind == Kind::Directory) {
                missing.push(line.to_owned());
                continue;
            }
            self.above(name, &mut files)?;
            self.add(name, partition, &inode, &mut files)?;
        }
        let first = (FIRST, first, 0o755);
        let own = own::FILES.map(|(name, text)| (name, text.as_bytes(), 0o644));
        for (name, bytes, mode) in own.into_iter().chain([first]) {
            self.above(name, &mut files)?;
            let head = plain(tar::Kind::File, mode, bytes.len() as u64);
            files.insert(name.to_owned(), (head, Bytes::Ours(bytes.to_vec())));
        }
        Ok((files, missing))
    }

    /// The file `name` of the phone: which partition has it, and what that says of it.
    fn find(&self, name: &str) -> Result<Option<(usize, Inode)>, Error> {
        let (top, rest) = name.split_once('/').unwrap_or((name, ""));
        // The first partition is the root: what is `/system` on the phone is a directory in it.
        let mounted = self.partitions.iter().skip(1);
        let at = mounted.clone().position(|(mount, _)| *mount == top);
        let (at, rest) = at.map_or((0, name), |at| (at + 1, rest));
        let Some((_, files)) = self.partitions.get(at) else {
            return Ok(None);
        };
        let bad = |e| unread(name, e);
        let mut inode = files.inode(files.root()).map_err(bad)?;
        for part in rest.split('/').filter(|part| !part.is_empty()) {
            if inode.kind != Kind::Directory {
                return Ok(None);
            }
            match files.lookup(inode.nid, part.as_bytes()) {
                Ok(nid) => inode = files.inode(nid).map_err(bad)?,
                Err(wasmshim_linux_erofs::Error::NotFound) => return Ok(None),
                Err(e) => return Err(bad(e)),
            }
        }
        Ok(Some((at, inode)))
    }

    /// Adds the directories that `name` is in: as the image has them, or as any other if it has none.
    fn above(&self, name: &str, files: &mut Files) -> Result<(), Error> {
        for (end, _) in name.match_indices('/') {
            let Some(directory) = name.get(..end).filter(|name| !files.contains_key(*name)) else {
                continue;
            };
            let there = self.find(directory)?;
            let there = there.filter(|(_, inode)| inode.kind == Kind::Directory);
            let one = match there {
                Some((partition, inode)) => self.told(directory, partition, &inode)?,
                None => (
                    plain(tar::Kind::Directory, 0o755, 0),
                    Bytes::Ours(Vec::new()),
                ),
            };
            files.insert(directory.to_owned(), one);
        }
        Ok(())
    }

    /// Adds a file, and with a directory all that is in it.
    fn add(
        &self,
        name: &str,
        partition: usize,
        inode: &Inode,
        files: &mut Files,
    ) -> Result<(), Error> {
        files.insert(name.to_owned(), self.told(name, partition, inode)?);
        if inode.kind != Kind::Directory {
            return Ok(());
        }
        let Some((_, there)) = self.partitions.get(partition) else {
            return Ok(());
        };
        let bad = |e| unread(name, e);
        for entry in there.read_dir(inode.nid).map_err(bad)? {
            if entry.name == b"." || entry.name == b".." {
                continue;
            }
            let inode = there.inode(entry.nid).map_err(bad)?;
            let own = text(name, entry.name)?;
            self.add(&format!("{name}/{own}"), partition, &inode, files)?;
        }
        Ok(())
    }

    /// What the image says of a file.
    fn told(&self, name: &str, partition: usize, inode: &Inode) -> Result<(Head, Bytes), Error> {
        let bad = |e| unread(name, e);
        let Some((_, files)) = self.partitions.get(partition) else {
            return Err(Error::new(format!("{name}: in no partition")));
        };
        let (kind, size, target) = match inode.kind {
            Kind::Regular => (tar::Kind::File, inode.size, String::new()),
            Kind::Directory => (tar::Kind::Directory, 0, String::new()),
            Kind::Symlink => {
                let target = files.read_link(inode.nid).map_err(bad)?;
                (tar::Kind::Link, 0, text(name, target)?)
            }
            _ => {
                return Err(Error::new(format!(
                    "{name}: neither a file nor a directory"
                )));
            }
        };
        let more = files.xattrs(inode.nid).map_err(bad)?;
        let label = more
            .into_iter()
            .find(|(name, _)| name == b"security.selinux");
        let label = label.map(|(_, mut label)| {
            // Some write the end of a text with it, as C has it.
            while label.last() == Some(&0) {
                label.pop();
            }
            label
        });
        let head = Head {
            kind,
            mode: u32::from(inode.mode) & 0o7777,
            user: inode.uid,
            group: inode.gid,
            size,
            target,
            label,
        };
        Ok((head, Bytes::There(partition, inode.nid)))
    }

    /// Writes `files` as a tar.
    fn pack(&self, files: &Files, to: &mut impl Write) -> Result<(), Error> {
        let bad = |e: std::io::Error| Error::new(format!("the phone's files: {e}"));
        let mut buffer = vec![0; 1 << 20];
        for (name, (head, bytes)) in files {
            tar::head(to, name, head).map_err(bad)?;
            if head.kind != tar::Kind::File {
                continue;
            }
            match bytes {
                Bytes::Ours(bytes) => to.write_all(bytes).map_err(bad)?,
                Bytes::There(partition, nid) => {
                    let Some((_, files)) = self.partitions.get(*partition) else {
                        continue;
                    };
                    let mut at = 0;
                    while at < head.size {
                        let count = files.read_at(*nid, at, &mut buffer);
                        let count = count.map_err(|e| unread(name, e))?;
                        let part = buffer.get(..count).filter(|part| !part.is_empty());
                        let part = part.ok_or_else(|| Error::new(format!("{name}: cut off")))?;
                        to.write_all(part).map_err(bad)?;
                        at += part.len() as u64;
                    }
                }
            }
            tar::fill(to, head.size).map_err(bad)?;
        }
        tar::end(to).map_err(bad)
    }
}

fn unread(name: &str, why: wasmshim_linux_erofs::Error) -> Error {
    Error::new(format!(
        "/{name}: it cannot be read from the image: {why:?}"
    ))
}

fn text(name: &str, bytes: Vec<u8>) -> Result<String, Error> {
    String::from_utf8(bytes).map_err(|_| Error::new(format!("/{name}: a name that is no text")))
}

/// What is said of a file that is not the image's.
fn plain(kind: tar::Kind, mode: u32, size: u64) -> Head {
    Head {
        kind,
        mode,
        user: 0,
        group: 0,
        size,
        target: String::new(),
        label: None,
    }
}

/// What is written through it, and its SHA-256.
struct Summed<W> {
    to: W,
    so_far: Sha256,
}

impl<W: Write> Summed<W> {
    fn new(to: W) -> Summed<W> {
        Summed {
            to,
            so_far: Sha256::new(),
        }
    }

    fn sum(self) -> String {
        let sum = self.so_far.finalize();
        sum.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

impl<W: Write> Write for Summed<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let count = self.to.write(bytes)?;
        self.so_far.update(bytes.get(..count).unwrap_or_default());
        Ok(count)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.to.flush()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::tar::tests::read;
    use super::{FIRST, SET, make, sum};
    use super::{disk, own, tar, zip};

    /// A file of a small partition: its place, its mode, its group and what it holds; a link holds where it leads, and a directory
    /// nothing. A directory comes before what is in it.
    type Small<'a> = (&'a str, u16, u16, &'a [u8]);

    const FILE: u16 = 0o100_000;
    const DIRECTORY: u16 = 0o040_000;
    const LINK: u16 = 0o120_000;

    /// An EROFS image with those files, none of them packed, each with a label that says its name.
    fn erofs(files: &[Small]) -> Vec<u8> {
        const BLOCK: usize = 4096;
        // The numbers of files count in 32 bytes from the second block on, where each has 256: itself and its label.
        let number = |at: usize| at * 8;
        let first = 1 + (files.len() * 256).div_ceil(BLOCK);
        let (mut heads, mut data) = (Vec::new(), Vec::new());
        for (at, (name, mode, group, bytes)) in files.iter().enumerate() {
            let mut entries: Vec<(&str, usize)> = vec![(".", at), ("..", 0)];
            let inside = files.iter().enumerate().filter_map(|(at, (other, ..))| {
                let rest = match *name {
                    "" => other,
                    name => other.strip_prefix(name)?.strip_prefix('/')?,
                };
                (!rest.is_empty() && !rest.contains('/')).then_some((rest, at))
            });
            entries.extend(inside);
            entries.sort();
            let bytes = match mode & 0o170_000 {
                DIRECTORY => {
                    let mut place = 12 * entries.len();
                    let mut heads = Vec::new();
                    let mut names = Vec::new();
                    for (name, at) in entries {
                        heads.extend((number(at) as u64).to_le_bytes());
                        heads.extend((place as u16).to_le_bytes());
                        heads.extend([0, 0]);
                        names.extend(name.bytes());
                        place += name.len();
                    }
                    [heads, names].concat()
                }
                _ => bytes.to_vec(),
            };
            let label = format!("label of /{name}\0");
            let more = (4 + "selinux".len() + label.len()).next_multiple_of(4);
            let mut head = Vec::new();
            // As it is and short; how many words of attributes there are.
            head.extend(
                [0, 1 + (more / 4) as u16, *mode, 1]
                    .map(u16::to_le_bytes)
                    .concat(),
            );
            head.extend([bytes.len() as u32, 0].map(u32::to_le_bytes).concat());
            let start = first + data.len() / BLOCK;
            head.extend([start as u32, at as u32].map(u32::to_le_bytes).concat());
            head.extend([0, *group, 0, 0].map(u16::to_le_bytes).concat());
            head.extend([0; 12]);
            // The names that begin with `security.` are of the sixth kind.
            head.extend([7, 6]);
            head.extend((label.len() as u16).to_le_bytes());
            head.extend(b"selinux");
            head.extend(label.bytes());
            assert!(head.len() <= 256);
            head.resize(256, 0);
            heads.extend(head);
            data.extend(bytes);
            data.resize(data.len().next_multiple_of(BLOCK), 0);
        }
        heads.resize((first - 1) * BLOCK, 0);
        let blocks = first + data.len() / BLOCK;
        let mut top = vec![0; BLOCK];
        top[1024..1028].copy_from_slice(&0xe0f5_e1e2u32.to_le_bytes());
        top[1024 + 12] = 12;
        top[1024 + 16] = files.len() as u8;
        top[1024 + 36..1024 + 40].copy_from_slice(&(blocks as u32).to_le_bytes());
        top[1024 + 40] = 1;
        [top, heads, data].concat()
    }

    /// A small phone's `super.img`.
    fn small() -> Vec<u8> {
        let large: Vec<u8> = (0..700_000u32).flat_map(u32::to_le_bytes).collect();
        let system = erofs(&[
            ("", DIRECTORY | 0o755, 0, b""),
            ("bin", LINK | 0o777, 0, b"/system/bin"),
            ("mnt", DIRECTORY | 0o700, 1000, b""),
            ("mnt/not", FILE | 0o644, 0, b"behind what is mounted"),
            ("system", DIRECTORY | 0o755, 0, b""),
            ("system/bin", DIRECTORY | 0o751, 2000, b""),
            ("system/bin/init", FILE | 0o750, 2000, b"init"),
            ("system/bin/not", FILE | 0o755, 0, b"not named"),
            ("system/lib64", DIRECTORY | 0o755, 0, b""),
            ("system/lib64/libc.so", FILE | 0o644, 0, &large),
            ("system/lib64/more", DIRECTORY | 0o755, 0, b""),
            ("system/lib64/more/one", FILE | 0o644, 0, b"1"),
            ("vendor", DIRECTORY | 0o755, 0, b""),
        ]);
        let vendor = erofs(&[
            ("", DIRECTORY | 0o755, 2000, b""),
            ("build.prop", FILE | 0o600, 0, b"a=b\n"),
        ]);
        let empty = erofs(&[("", DIRECTORY | 0o755, 0, b"")]);
        disk::tests::sparse(&disk::tests::disk(&[
            ("system_a", system),
            ("vendor_a", vendor),
            ("odm_a", empty.clone()),
            ("product_a", empty.clone()),
            ("system_ext_a", empty),
        ]))
    }

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join("oxidroid-ground").join(name);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_phone_is_made_of_an_image() {
        let folder = folder("a-phone");
        let [image, to, scratch] = ["img.zip", "set.tar", "super.img"].map(|n| folder.join(n));
        let mut before = None;
        for packed in [true, false] {
            let disk = small();
            let entries: [(&str, &[u8], bool); 2] = [
                ("boot.img", b"never read", false),
                ("super.img", &disk, packed),
            ];
            fs::write(&image, zip::tests::zip(&entries, packed)).unwrap();
            let made = make(&image, b"first", &scratch, &to).unwrap();
            assert!(!scratch.exists());
            assert_eq!(made.sum, sum(&to).unwrap());
            assert!(made.missing.contains(&"/system/bin/logd".to_owned()));
            assert!(!made.missing.contains(&"/system/bin/init".to_owned()));
            // The same bytes, however it was packed.
            assert_eq!(*before.get_or_insert(made.sum.clone()), made.sum);

            let files = read(&fs::read(&to).unwrap());
            assert_eq!(files.len(), made.files);
            let find = |name: &str| files.iter().find(|(own, ..)| own == name);
            let (_, init, bytes) = find("system/bin/init").unwrap();
            assert_eq!(
                (init.mode, init.group, bytes.as_slice()),
                (0o750, 2000, &b"init"[..])
            );
            assert_eq!(
                init.label.as_deref(),
                Some(&b"label of /system/bin/init"[..])
            );
            let (_, libc, bytes) = find("system/lib64/libc.so").unwrap();
            assert_eq!((libc.size, bytes.len()), (2_800_000, 2_800_000));
            assert!(
                bytes
                    .chunks(4)
                    .zip(0u32..)
                    .all(|(four, n)| four == n.to_le_bytes())
            );
            assert!(find("system/lib64/more/one").is_some());
            let (_, link, _) = find("bin").unwrap();
            assert_eq!(
                (link.kind, link.target.as_str()),
                (tar::Kind::Link, "/system/bin")
            );
            let (_, mnt, _) = find("mnt/").unwrap();
            assert_eq!(
                (mnt.mode, mnt.group, mnt.kind),
                (0o700, 1000, tar::Kind::Directory)
            );
            // What is mounted there is its own root's: its owner, and its label.
            let (_, vendor, _) = find("vendor/").unwrap();
            assert_eq!(vendor.group, 2000);
            assert_eq!(vendor.label.as_deref(), Some(&b"label of /"[..]));
            assert_eq!(find("vendor/build.prop").unwrap().2, b"a=b\n");
            let (_, apex, _) = find("apex/").unwrap();
            assert_eq!((apex.mode, apex.label.as_deref()), (0o755, None));
            for not in ["mnt/not", "system/bin/not"] {
                assert!(find(not).is_none(), "{not}");
            }
            for (name, text) in own::FILES {
                assert_eq!(find(name).unwrap().2, text.as_bytes());
            }
            assert_eq!(find(FIRST).unwrap().2, b"first");
            // Each directory is before what is in it.
            for (at, (name, ..)) in files.iter().enumerate() {
                let above = name.trim_end_matches('/').rsplit_once('/');
                let above = above.map(|(above, _)| format!("{above}/"));
                assert!(above.is_none_or(|a| files[..at].iter().any(|(name, ..)| *name == a)));
            }
        }
    }

    #[test]
    fn no_image_is_told() {
        let folder = folder("no-phone");
        let [image, to, scratch] = ["img.zip", "set.tar", "super.img"].map(|n| folder.join(n));
        for (name, bytes, why) in [
            ("boot.img", &b"x"[..], "there is no super.img in it"),
            ("super.img", b"x", "cut off"),
            ("super.img", &[0; 1 << 14], "without a table"),
        ] {
            fs::write(&image, zip::tests::zip(&[(name, bytes, true)], false)).unwrap();
            let said = make(&image, b"", &scratch, &to).unwrap_err().to_string();
            assert!(said.contains(why), "{said}");
            assert!(!scratch.exists());
        }
    }

    #[test]
    fn the_list_names_each_file_once() {
        let mut lines: Vec<&str> = SET
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        assert!(
            lines
                .iter()
                .all(|line| line.trim_start_matches("= ").starts_with('/'))
        );
        lines.sort_unstable();
        let whole = lines.iter().filter(|line| line.ends_with('/')).copied();
        for whole in whole.collect::<Vec<_>>() {
            assert_eq!(
                lines.iter().filter(|line| line.starts_with(whole)).count(),
                1,
                "{whole}"
            );
        }
        let count = lines.len();
        lines.dedup();
        assert_eq!(lines.len(), count);
    }
}
