//! The partitions of a phone's disk, out of the form in which `super.img` comes.
//!
//! That form is two in one. Android's sparse image leaves out what is empty (its header and chunks: `sparse_format.h`), and the
//! disk in it is cut into logical partitions, whose table is near its beginning (`metadata_format.h` of `liblp`).

use std::cell::RefCell;
use std::io::{Read, Seek};
use std::rc::Rc;

use wasmshim_linux_erofs::Source as _;

use super::pieces::{From, Pieces};

/// What begins a sparse image.
const SPARSE: u32 = 0xed26_ff3a;
/// What begins the geometry of the table of partitions, which is a page behind the disk's first.
const GEOMETRY: u32 = 0x616c_4467;
const GEOMETRY_AT: u64 = 4096;
/// What begins the table itself, which is behind the geometry and its copy.
const TABLE: u32 = 0x414c_5030;
const TABLE_AT: u64 = 12288;
/// The table counts in these.
const SECTOR: u64 = 512;

/// The disk in the `size` bytes of `file` from `at` on, sparse or not.
pub(crate) fn whole<F: Read + Seek>(
    file: Rc<RefCell<F>>,
    at: u64,
    size: u64,
) -> Result<Pieces<F>, &'static str> {
    let cut = "an image that is cut off";
    let image = Pieces::of(file, at, size).ok_or(cut)?;
    if image.u32(0).ok_or(cut)? != SPARSE {
        return Ok(image);
    }
    let sizes: [u8; 4] = image.bytes(8).ok_or(cut)?;
    let [header, chunk_header] =
        [[sizes[0], sizes[1]], [sizes[2], sizes[3]]].map(|two| u64::from(u16::from_le_bytes(two)));
    let block = u64::from(image.u32(12).ok_or(cut)?);
    let blocks = u64::from(image.u32(16).ok_or(cut)?);
    let chunks = image.u32(20).ok_or(cut)?;
    let mut disk = image.beside();
    let mut at = header;
    for _ in 0..chunks {
        let kind = image.u32(at).ok_or(cut)? & 0xffff;
        let size = u64::from(image.u32(at + 4).ok_or(cut)?);
        let size = size.checked_mul(block).ok_or(cut)?;
        let all = u64::from(image.u32(at + 8).ok_or(cut)?);
        let data = at + chunk_header;
        match kind {
            // The blocks themselves.
            0xcac1 => disk.take(&image, data, size).ok_or(cut)?,
            // One word for all of them.
            0xcac2 => {
                let word = From::Fill(image.bytes(data).ok_or(cut)?);
                disk.add(size, word).ok_or(cut)?;
            }
            // Whatever: nothing reads them.
            0xcac3 => disk.add(size, From::Fill([0; 4])).ok_or(cut)?,
            // A sum of what came so far.
            0xcac4 => {}
            _ => return Err("a sparse image with a kind of chunk that is not known here"),
        }
        // A chunk of no size would be read for ever.
        at = at.checked_add(all.max(chunk_header.max(1))).ok_or(cut)?;
    }
    match disk.size() == blocks.saturating_mul(block) {
        true => Ok(disk),
        false => Err("a sparse image that is not as large as it says"),
    }
}

/// The partition of `disk` with one of `names`; `None` if it has none of them.
pub(crate) fn partition<F: Read + Seek>(
    disk: &Pieces<F>,
    names: &[&str],
) -> Result<Option<Pieces<F>>, &'static str> {
    let cut = "a table of partitions that is cut off";
    if disk.u32(GEOMETRY_AT) != Some(GEOMETRY) || disk.u32(TABLE_AT) != Some(TABLE) {
        return Err("a disk without a table of logical partitions");
    }
    let head = |at: u64| disk.u32(TABLE_AT + at).map(u64::from).ok_or(cut);
    let tables = TABLE_AT + head(8)?;
    let (partitions, count, size) = (tables + head(80)?, head(84)?, head(88)?);
    let (extents, extent_size) = (tables + head(92)?, head(100)?);
    for at in (0..count).map(|i| partitions + i * size) {
        let name: [u8; 36] = disk.bytes(at).ok_or(cut)?;
        let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
        if !names.iter().any(|wanted| wanted.as_bytes() == name) {
            continue;
        }
        let first = u64::from(disk.u32(at + 40).ok_or(cut)?);
        let count = u64::from(disk.u32(at + 44).ok_or(cut)?);
        let mut partition = disk.beside();
        for at in (first..first + count).map(|i| extents + i * extent_size) {
            let sectors = disk.u64(at).ok_or(cut)?;
            let start = disk.u64(at + 12).ok_or(cut)?;
            let bytes = |sectors: u64| sectors.checked_mul(SECTOR).ok_or(cut);
            match disk.u32(at + 8).ok_or(cut)? {
                0 => partition
                    .take(disk, bytes(start)?, bytes(sectors)?)
                    .ok_or(cut)?,
                // Empty.
                1 => partition
                    .add(bytes(sectors)?, From::Fill([0; 4]))
                    .ok_or(cut)?,
                _ => return Err("a partition with a kind of extent that is not known here"),
            }
        }
        return Ok(Some(partition));
    }
    Ok(None)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::RefCell;
    use std::io::Cursor;
    use std::rc::Rc;

    use wasmshim_linux_erofs::Source as _;

    use super::{partition, whole};

    /// A disk of those partitions, each in two extents that do not lie in their order.
    pub(crate) fn disk(partitions: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let (mut names, mut extents) = (Vec::new(), Vec::new());
        // The table takes the first MiB.
        let mut data = vec![0; 1 << 20];
        for (at, (name, bytes)) in partitions.iter().enumerate() {
            let mut entry = name.as_bytes().to_vec();
            entry.resize(36, 0);
            entry.extend([0, 2 * at as u32, 2, 0].map(u32::to_le_bytes).concat());
            names.extend(entry);
            let (first, second) = bytes.split_at(512.min(bytes.len()));
            let after = data.len() as u64 / 512;
            let sectors = |bytes: &[u8]| bytes.len().div_ceil(512) as u64;
            for (part, start) in [(first, after + sectors(second)), (second, after)] {
                extents.extend(sectors(part).to_le_bytes());
                extents.extend(0u32.to_le_bytes());
                extents.extend(start.to_le_bytes());
                extents.extend(0u32.to_le_bytes());
            }
            data.extend(second);
            data.resize(data.len().next_multiple_of(512), 0);
            data.extend(first);
            data.resize(data.len().next_multiple_of(512), 0);
        }
        data[4096..4100].copy_from_slice(&0x616c_4467u32.to_le_bytes());
        let mut table = [0; 128];
        table[..4].copy_from_slice(&0x414c_5030u32.to_le_bytes());
        let count = partitions.len() as u32;
        for (at, number) in [
            (8, 128),
            (80, 0),
            (84, count),
            (88, 52),
            (92, names.len() as u32),
            (96, 2 * count),
            (100, 24),
        ] {
            table[at..at + 4].copy_from_slice(&number.to_le_bytes());
        }
        let table = [&table[..], &names, &extents].concat();
        data[12288..12288 + table.len()].copy_from_slice(&table);
        data
    }

    /// The same disk as a sparse image: what is all zeros left out, what is one word said once.
    pub(crate) fn sparse(disk: &[u8]) -> Vec<u8> {
        const BLOCK: usize = 4096;
        let mut chunks: Vec<(u16, u32, Vec<u8>)> = Vec::new();
        for block in disk.chunks(BLOCK) {
            let word = [block[0], block[1], block[2], block[3]];
            let mut block = block.to_vec();
            block.resize(BLOCK, 0);
            let one = block.chunks(4).all(|four| four == word);
            let (kind, data) = match one {
                true if word == [0; 4] => (0xcac3, Vec::new()),
                true => (0xcac2, word.to_vec()),
                false => (0xcac1, block),
            };
            match chunks.last_mut() {
                Some(last) if last.0 == kind && (kind != 0xcac2 || last.2 == data) => {
                    last.1 += 1;
                    if kind == 0xcac1 {
                        last.2.extend(data);
                    }
                }
                _ => chunks.push((kind, 1, data)),
            }
        }
        chunks.push((0xcac4, 0, vec![1, 2, 3, 4]));
        let mut image = 0xed26_ff3au32.to_le_bytes().to_vec();
        image.extend([1, 0, 28, 12].map(u16::to_le_bytes).concat());
        let blocks = disk.len().div_ceil(BLOCK);
        let numbers = [BLOCK as u32, blocks as u32, chunks.len() as u32, 0];
        image.extend(numbers.map(u32::to_le_bytes).concat());
        for (kind, blocks, data) in chunks {
            image.extend([kind, 0].map(u16::to_le_bytes).concat());
            image.extend(
                [blocks, 12 + data.len() as u32]
                    .map(u32::to_le_bytes)
                    .concat(),
            );
            image.extend(data);
        }
        image
    }

    #[test]
    fn partitions_are_put_together() {
        let system: Vec<u8> = (0..3000u32).flat_map(u32::to_le_bytes).collect();
        let vendor = vec![[1, 2, 3, 4]; 4096].concat();
        let raw = disk(&[("system_a", system.clone()), ("vendor_a", vendor.clone())]);
        let sparse = sparse(&raw);
        assert!(sparse.len() < raw.len() / 10);
        for image in [raw, sparse] {
            let size = image.len() as u64;
            // Not at the beginning of its file.
            let file = Rc::new(RefCell::new(Cursor::new([b"zip".to_vec(), image].concat())));
            let disk = whole(file, 3, size).unwrap();
            for (names, bytes) in [
                (["system", "system_a"], &system),
                (["vendor", "vendor_a"], &vendor),
            ] {
                let part = partition(&disk, &names).unwrap().unwrap();
                assert_eq!(part.size(), bytes.len().next_multiple_of(512) as u64);
                let mut read = vec![0; bytes.len()];
                assert!(part.read_at(0, &mut read));
                assert!(read == *bytes);
            }
            assert!(partition(&disk, &["odm"]).unwrap().is_none());
        }
    }

    #[test]
    fn what_is_cut_off_is_told() {
        let image = sparse(&disk(&[("system", vec![5; 9000])]));
        // At its end is a sum, which is not looked at.
        for end in (0..image.len() - 4).step_by(7) {
            let file = Rc::new(RefCell::new(Cursor::new(image[..end].to_vec())));
            let disk = whole(file, 0, end as u64);
            assert!(
                disk.and_then(|disk| partition(&disk, &["system"])).is_err(),
                "{end}"
            );
        }
    }
}
