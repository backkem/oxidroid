//! A tar as POSIX has it (`pax`): the form in which wasmshim takes a file system. Each file's SELinux label goes along as GNU tar
//! writes extended attributes.

use std::io::{self, Write};

/// What a file is, in the letters of the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    File = b'0' as isize,
    Link = b'2' as isize,
    Directory = b'5' as isize,
}

/// All that is said of a file but its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) kind: Kind,
    pub(crate) mode: u32,
    pub(crate) user: u32,
    pub(crate) group: u32,
    pub(crate) size: u64,
    /// Where a link leads.
    pub(crate) target: String,
    pub(crate) label: Option<Vec<u8>>,
}

/// Writes what comes before the bytes of the file `name`, which has no `/` before it. Its bytes follow, and [`fill`] after them.
pub(crate) fn head(to: &mut impl Write, name: &str, head: &Head) -> io::Result<()> {
    let slash = if head.kind == Kind::Directory {
        "/"
    } else {
        ""
    };
    let name = format!("{name}{slash}");
    let mut more = Vec::new();
    if name.len() > 100 {
        record(&mut more, "path", name.as_bytes());
    }
    if head.target.len() > 100 {
        record(&mut more, "linkpath", head.target.as_bytes());
    }
    if let Some(label) = &head.label {
        record(&mut more, "SCHILY.xattr.security.selinux", label);
    }
    if !more.is_empty() {
        let size = more.len() as u64;
        to.write_all(&block(b"PaxHeader", b"", b'x', 0o644, [0, 0], size))?;
        to.write_all(&more)?;
        fill(to, size)?;
    }
    let owner = [head.user, head.group];
    let target = head.target.as_bytes();
    let kind = head.kind as u8;
    to.write_all(&block(
        name.as_bytes(),
        target,
        kind,
        head.mode,
        owner,
        head.size,
    ))
}

/// Fills a file of `size` bytes up to a whole block.
pub(crate) fn fill(to: &mut impl Write, size: u64) -> io::Result<()> {
    let rest = (512 - size % 512) % 512;
    to.write_all([0; 512].get(..rest as usize).unwrap_or_default())
}

/// Ends the tar: two empty blocks.
pub(crate) fn end(to: &mut impl Write) -> io::Result<()> {
    to.write_all(&[0; 1024])
}

/// `LENGTH KEY=VALUE`, the length its own as well.
fn record(to: &mut Vec<u8>, key: &str, value: &[u8]) {
    let rest = key.len() + value.len() + 3;
    let mut length = rest + 1;
    while rest + length.to_string().len() != length {
        length += 1;
    }
    to.extend(format!("{length} {key}=").bytes());
    to.extend(value);
    to.push(b'\n');
}

fn block(name: &[u8], target: &[u8], kind: u8, mode: u32, owner: [u32; 2], size: u64) -> [u8; 512] {
    let mut block = [0; 512];
    let mut put = |at: usize, room: usize, bytes: &[u8]| {
        let bytes = bytes.get(..room.min(bytes.len())).unwrap_or_default();
        if let Some(place) = block.get_mut(at..at + bytes.len()) {
            place.copy_from_slice(bytes);
        }
    };
    put(0, 100, name);
    put(100, 8, format!("{mode:07o}").as_bytes());
    put(108, 8, format!("{:07o}", owner[0]).as_bytes());
    put(116, 8, format!("{:07o}", owner[1]).as_bytes());
    put(124, 12, format!("{size:011o}").as_bytes());
    put(136, 12, format!("{:011o}", 0).as_bytes());
    // The sum is taken with spaces in its own place.
    put(148, 8, b"        ");
    put(156, 1, &[kind]);
    put(157, 100, target);
    put(257, 8, b"ustar\x0000");
    let sum: u32 = block.iter().map(|byte| u32::from(*byte)).sum();
    let sum = format!("{sum:06o}\0");
    block[148..155].copy_from_slice(sum.as_bytes());
    block
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{Head, Kind, end, fill, head};

    /// What a tar holds: the names of its files, what is said of each, and its bytes. Only what is written here is read.
    pub(crate) fn read(mut tar: &[u8]) -> Vec<(String, Head, Vec<u8>)> {
        let text = |bytes: &[u8]| {
            let bytes = bytes.split(|byte| *byte == 0).next().unwrap();
            String::from_utf8(bytes.to_vec()).unwrap()
        };
        let number = |bytes: &[u8]| u64::from_str_radix(&text(bytes), 8).unwrap();
        let mut files = Vec::new();
        let (mut path, mut target, mut label) = (None, None, None);
        while tar[0] != 0 {
            let (block, rest) = tar.split_at(512);
            let sum: u32 = block.iter().map(|b| u32::from(*b)).sum();
            let own: u32 = block[148..156].iter().map(|b| u32::from(*b)).sum();
            assert_eq!(number(&block[148..154]), u64::from(sum - own + 8 * 32));
            let size = number(&block[124..135]) as usize;
            let data = &rest[..size];
            tar = &rest[size.next_multiple_of(512)..];
            let kind = match block[156] {
                b'x' => {
                    let mut data = data;
                    while !data.is_empty() {
                        let space = data.iter().position(|b| *b == b' ').unwrap();
                        let length: usize = text(&data[..space]).parse().unwrap();
                        let one = &data[space + 1..length - 1];
                        assert_eq!(data[length - 1], b'\n');
                        let is = one.iter().position(|b| *b == b'=').unwrap();
                        let value = one[is + 1..].to_vec();
                        match &one[..is] {
                            b"path" => path = Some(text(&value)),
                            b"linkpath" => target = Some(text(&value)),
                            b"SCHILY.xattr.security.selinux" => label = Some(value),
                            other => panic!("{other:?}"),
                        }
                        data = &data[length..];
                    }
                    continue;
                }
                b'0' => Kind::File,
                b'2' => Kind::Link,
                b'5' => Kind::Directory,
                other => panic!("{other}"),
            };
            let head = Head {
                kind,
                mode: number(&block[100..108]) as u32,
                user: number(&block[108..116]) as u32,
                group: number(&block[116..124]) as u32,
                size: size as u64,
                target: target.take().unwrap_or_else(|| text(&block[157..257])),
                label: label.take(),
            };
            let name = path.take().unwrap_or_else(|| text(&block[..100]));
            files.push((name, head, data.to_vec()));
        }
        assert_eq!(tar, [0; 1024]);
        files
    }

    #[test]
    fn what_is_written_is_read() {
        let long = "a/".repeat(60);
        let file = Head {
            kind: Kind::File,
            mode: 0o4750,
            user: 0,
            group: 2000,
            size: 513,
            target: String::new(),
            label: Some(b"u:object_r:su_exec:s0".to_vec()),
        };
        let link = Head {
            kind: Kind::Link,
            size: 0,
            target: format!("/{long}b"),
            label: None,
            ..file.clone()
        };
        let directory = Head {
            kind: Kind::Directory,
            target: String::new(),
            ..link.clone()
        };
        // A label that takes the record's length from two digits to three, with its own two.
        let longer = Head {
            label: Some(vec![b'x'; 66]),
            ..directory.clone()
        };
        let mut tar = Vec::new();
        head(&mut tar, "system/xbin/su", &file).unwrap();
        tar.extend([7; 513]);
        fill(&mut tar, 513).unwrap();
        head(&mut tar, &format!("{long}c"), &link).unwrap();
        head(&mut tar, "mnt", &directory).unwrap();
        head(&mut tar, "dev", &longer).unwrap();
        end(&mut tar).unwrap();
        let expected = [
            ("system/xbin/su".to_owned(), file, vec![7; 513]),
            (format!("{long}c"), link, vec![]),
            ("mnt/".to_owned(), directory, vec![]),
            ("dev/".to_owned(), longer, vec![]),
        ];
        assert_eq!(read(&tar), expected);
    }
}
