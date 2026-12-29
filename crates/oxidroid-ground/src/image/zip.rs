//! One entry of a zip that is too large to be held in memory, by PKWARE's `APPNOTE.TXT`, with the numbers of eight bytes that a
//! large one has (its Zip64).

use std::io::{self, Read, Seek, SeekFrom, Write};

use flate2::Crc;
use flate2::read::DeflateDecoder;

/// Where the bytes of an entry are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    /// Their place in the zip.
    pub(crate) at: u64,
    /// How many there are of them in it.
    packed: u64,
    /// And how many when they are unpacked.
    pub(crate) size: u64,
    crc: u32,
    /// Whether they are there as they are.
    pub(crate) stored: bool,
}

/// The entry of `zip` named `name`.
pub(crate) fn find(zip: &mut (impl Read + Seek), name: &str) -> io::Result<Entry> {
    let bad = |why: &str| io::Error::new(io::ErrorKind::InvalidData, why.to_owned());
    let size = zip.seek(SeekFrom::End(0))?;
    // The end of the central directory is the last thing in it, but for a comment.
    let tail = size.min(22 + 0xffff);
    let end = read(zip, size - tail, tail)?;
    let at = end.windows(4).rposition(|four| four == b"PK\x05\x06");
    let at = at.ok_or_else(|| bad("not a zip"))?;
    let end_at = size - tail + at as u64;
    let cut = || bad("a zip that is cut off");
    let end = end
        .get(at..)
        .filter(|end| end.len() >= 22)
        .ok_or_else(cut)?;
    let mut entries = u64::from(u16_at(end, 10).ok_or_else(cut)?);
    let mut length = u64::from(u32_at(end, 12).ok_or_else(cut)?);
    let mut start = u64::from(u32_at(end, 16).ok_or_else(cut)?);
    if let Some(before) = end_at.checked_sub(20)
        && let locator = read(zip, before, 20)?
        && locator.starts_with(b"PK\x06\x07")
    {
        let large = read(zip, u64_at(&locator, 8).ok_or_else(cut)?, 56)?;
        if !large.starts_with(b"PK\x06\x06") {
            return Err(bad("a zip whose end is not where it says"));
        }
        entries = u64_at(&large, 32).ok_or_else(cut)?;
        length = u64_at(&large, 40).ok_or_else(cut)?;
        start = u64_at(&large, 48).ok_or_else(cut)?;
    }
    if start.checked_add(length).is_none_or(|end| end > size) {
        return Err(cut());
    }
    let directory = read(zip, start, length)?;
    let mut at = 0;
    for _ in 0..entries {
        let entry = directory.get(at..).unwrap_or_default();
        if !entry.starts_with(b"PK\x01\x02") {
            return Err(bad("a zip whose directory is damaged"));
        }
        let own = |at| u16_at(entry, at).map(usize::from).ok_or_else(cut);
        let (title, extra, comment) = (own(28)?, own(30)?, own(32)?);
        if entry.get(46..46 + title) == Some(name.as_bytes()) {
            let extra = entry.get(46 + title..46 + title + extra);
            return place(zip, entry, extra.ok_or_else(cut)?)?
                .ok_or_else(|| bad("an entry that is packed in a way that is not known here"));
        }
        at += 46 + title + extra + comment;
    }
    let why = format!("there is no {name} in it");
    Err(io::Error::new(io::ErrorKind::NotFound, why))
}

/// Where the bytes are of the entry that the directory tells of in `entry`; `None` if they are packed in another way than
/// two, or not to be read by everybody.
fn place(zip: &mut (impl Read + Seek), entry: &[u8], extra: &[u8]) -> io::Result<Option<Entry>> {
    let cut = || io::Error::new(io::ErrorKind::InvalidData, "a zip that is cut off");
    let half = |at| u16_at(entry, at).ok_or_else(cut);
    let word = |at| u32_at(entry, at).ok_or_else(cut);
    let mut numbers = large(extra);
    // A number that does not fit has its largest value here, and its own in the entry's extra field.
    let mut number = |at| -> io::Result<u64> {
        match word(at)? {
            u32::MAX => numbers.next().ok_or_else(cut),
            small => Ok(small.into()),
        }
    };
    let size = number(24)?;
    let packed = number(20)?;
    let header = number(42)?;
    let stored = match half(10)? {
        0 if size == packed => true,
        8 => false,
        _ => return Ok(None),
    };
    if half(8)? & 1 != 0 {
        return Ok(None);
    }
    // The entry's own header says once more how long its name is, and its own extra field.
    let own = read(zip, header, 30)?;
    if !own.starts_with(b"PK\x03\x04") {
        return Err(cut());
    }
    let of = |at| u16_at(&own, at).map(u64::from).ok_or_else(cut);
    Ok(Some(Entry {
        at: header + 30 + of(26)? + of(28)?,
        packed,
        size,
        crc: word(16)?,
        stored,
    }))
}

/// The numbers of eight bytes in an extra field.
fn large(mut extra: &[u8]) -> impl Iterator<Item = u64> {
    let mut found: &[u8] = &[];
    while let (Some(id), Some(size)) = (u16_at(extra, 0), u16_at(extra, 2)) {
        let end = 4 + usize::from(size);
        if id == 1 {
            found = extra.get(4..end).unwrap_or_default();
        }
        extra = extra.get(end..).unwrap_or_default();
    }
    let (numbers, _) = found.as_chunks();
    numbers.iter().map(|eight| u64::from_le_bytes(*eight))
}

impl Entry {
    /// Writes what the entry holds to `to`, and finds it to be what was packed.
    pub(crate) fn unpack(
        &self,
        zip: &mut (impl Read + Seek),
        to: &mut impl Write,
    ) -> io::Result<()> {
        zip.seek(SeekFrom::Start(self.at))?;
        let packed = io::BufReader::with_capacity(1 << 20, zip.take(self.packed));
        let mut from: Box<dyn Read + '_> = match self.stored {
            true => Box::new(packed),
            false => Box::new(DeflateDecoder::new(packed)),
        };
        let (mut crc, mut size) = (Crc::new(), 0);
        let mut buffer = vec![0; 1 << 20];
        loop {
            let count = from.read(&mut buffer)?;
            let part = buffer.get(..count).unwrap_or_default();
            if part.is_empty() {
                break;
            }
            crc.update(part);
            size += part.len() as u64;
            to.write_all(part)?;
        }
        if (size, crc.sum()) != (self.size, self.crc) {
            let why = "the zip is damaged: an entry is not what was packed";
            return Err(io::Error::new(io::ErrorKind::InvalidData, why));
        }
        Ok(())
    }
}

fn read(zip: &mut (impl Read + Seek), at: u64, size: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    zip.seek(SeekFrom::Start(at))?;
    zip.take(size).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != size {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let two = bytes.get(at..)?.first_chunk()?;
    Some(u16::from_le_bytes(*two))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..)?.first_chunk()?;
    Some(u32::from_le_bytes(*four))
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    let eight = bytes.get(at..)?.first_chunk()?;
    Some(u64::from_le_bytes(*eight))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::{Cursor, Write};

    use flate2::Crc;
    use flate2::write::DeflateEncoder;

    use super::find;

    /// A zip of `entries`, each packed if its bool says so; with every number as a large zip has it if `large`.
    pub(crate) fn zip(entries: &[(&str, &[u8], bool)], large: bool) -> Vec<u8> {
        let (mut zip, mut directory) = (Vec::new(), Vec::new());
        for (name, bytes, packed) in entries {
            let at = zip.len() as u64;
            let mut crc = Crc::new();
            crc.update(bytes);
            let mut to = DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
            to.write_all(bytes).unwrap();
            let data = if *packed {
                to.finish().unwrap()
            } else {
                bytes.to_vec()
            };
            let method = if *packed { 8u16 } else { 0 };
            let sizes = [data.len() as u64, bytes.len() as u64];
            let head = |numbers: [u32; 2], extra: u16| {
                let mut head = [20, 0, method, 0, 0].map(u16::to_le_bytes).concat();
                head.extend(
                    [crc.sum(), numbers[0], numbers[1]]
                        .map(u32::to_le_bytes)
                        .concat(),
                );
                head.extend([name.len() as u16, extra].map(u16::to_le_bytes).concat());
                head
            };
            zip.extend(b"PK\x03\x04");
            // Its extra field is not the directory's, and says nothing.
            zip.extend(head(sizes.map(|n| n as u32), 5));
            zip.extend(name.as_bytes());
            zip.extend([9, 9, 1, 0, 7]);
            zip.extend(&data);
            directory.extend(b"PK\x01\x02\x14\x00");
            let (numbers, extra, place) = match large {
                true => {
                    let mut extra = vec![7, 7, 2, 0, 0, 0, 1, 0, 24, 0];
                    extra.extend([sizes[1], sizes[0], at].map(u64::to_le_bytes).concat());
                    ([u32::MAX; 2], extra, u32::MAX)
                }
                false => (sizes.map(|n| n as u32), Vec::new(), at as u32),
            };
            directory.extend(head(numbers, extra.len() as u16));
            directory.extend([0; 10]);
            directory.extend(place.to_le_bytes());
            directory.extend(name.as_bytes());
            directory.extend(extra);
        }
        let start = zip.len() as u64;
        zip.extend(&directory);
        let count = entries.len() as u64;
        if large {
            let end = zip.len() as u64;
            zip.extend(b"PK\x06\x06");
            zip.extend([0; 20]);
            zip.extend(
                [count, count, directory.len() as u64, start]
                    .map(u64::to_le_bytes)
                    .concat(),
            );
            zip.extend(b"PK\x06\x07\0\0\0\0");
            zip.extend(end.to_le_bytes());
            zip.extend(1u32.to_le_bytes());
        }
        zip.extend(b"PK\x05\x06\0\0\0\0");
        let small = |n: u64| if large { u32::MAX } else { n as u32 };
        zip.extend([small(count) as u16; 2].map(u16::to_le_bytes).concat());
        zip.extend(
            [small(directory.len() as u64), small(start)]
                .map(u32::to_le_bytes)
                .concat(),
        );
        zip.extend([3, 0]);
        zip.extend(b"end");
        zip
    }

    #[test]
    fn an_entry_is_found_and_unpacked() {
        let entries: [(&str, &[u8], bool); 3] = [
            ("one", b"1", false),
            ("super.img", &[7; 5000], true),
            ("three", b"3", false),
        ];
        for large in [false, true] {
            let bytes = zip(&entries, large);
            for (name, bytes_of, packed) in entries {
                let mut zip = Cursor::new(&bytes);
                let entry = find(&mut zip, name).unwrap();
                assert_eq!((entry.size, entry.stored), (bytes_of.len() as u64, !packed));
                let mut out = Vec::new();
                entry.unpack(&mut zip, &mut out).unwrap();
                assert_eq!(out, bytes_of);
            }
            let none = find(&mut Cursor::new(&bytes), "two").unwrap_err();
            assert_eq!(none.to_string(), "there is no two in it");
        }
    }

    #[test]
    fn a_damaged_zip_is_none() {
        let entries: [(&str, &[u8], bool); 1] = [("super.img", &[7; 5000], true)];
        let whole = zip(&entries, true);
        for end in 0..whole.len() - 3 {
            assert!(find(&mut Cursor::new(&whole[..end]), "super.img").is_err());
        }
        let mut other = zip(&[("super.img", b"what is stored", false)], false);
        let at = other.windows(5).position(|five| five == b"store").unwrap();
        other[at] ^= 1;
        let mut zip = Cursor::new(other);
        let entry = find(&mut zip, "super.img").unwrap();
        assert!(entry.unpack(&mut zip, &mut Vec::new()).is_err());
    }
}
