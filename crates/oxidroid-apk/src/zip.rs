//! An APK as a phone loads it without extracting anything: a plain zip (PKWARE's APPNOTE, version 2.0
//! features only) whose entries are stored, not compressed, each entry's data at an offset aligned as the
//! loader needs: a native library on a 16 KiB boundary, so the dynamic linker maps it straight out of the
//! archive (`dlopen("app.apk!/lib/arm64-v8a/libx.so")`), and everything else on 4 bytes, as `zipalign -p`
//! leaves it.
//!
//! The padding is an extra field of the local header with the id `zipalign` uses (`0xd935`: the alignment as
//! a 16-bit number, then zeros). Times are the zip epoch (1980-01-01 00:00), so the same entries give the same
//! bytes.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::vec::Vec;

use crate::error::Error;

/// A native library's alignment: the largest page size a phone's kernel uses.
pub(crate) const LIBRARY_ALIGN: usize = 16 * 1024;
/// Any other entry's alignment.
pub(crate) const OTHER_ALIGN: usize = 4;
/// The extra field `zipalign` pads with.
const ALIGN_EXTRA_ID: u16 = 0xd935;

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
/// 1980-01-01, the zip epoch, as a DOS date.
const DOS_DATE: u16 = (1 << 5) | 1;

/// One entry: its name in the archive and its bytes.
#[derive(Debug, Clone, Copy)]
pub struct Entry<'a> {
    /// Its name, with `/` between its parts.
    pub name: &'a str,
    /// Its bytes.
    pub data: &'a [u8],
}

/// The alignment an entry's data gets: [`LIBRARY_ALIGN`] for `lib/<abi>/<name>.so`, else
/// [`OTHER_ALIGN`].
pub(crate) fn alignment(name: &str) -> usize {
    if name.starts_with("lib/") && name.ends_with(".so") {
        LIBRARY_ALIGN
    } else {
        OTHER_ALIGN
    }
}

/// CRC-32 (ISO 3309, the polynomial `0xedb88320` reflected), as zip records it.
pub(crate) fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    !data
        .iter()
        .fold(!0u32, |c, &b| table[usize::from((c as u8) ^ b)] ^ (c >> 8))
}

fn u16_of(n: usize) -> Result<u16, Error> {
    u16::try_from(n).map_err(|_| Error::new("an entry, or the archive, is larger than a zip holds"))
}

fn u32_of(n: usize) -> Result<u32, Error> {
    u32::try_from(n).map_err(|_| Error::new("an entry, or the archive, is larger than a zip holds"))
}

/// The archive of `entries`, in the order given.
///
/// # Errors
/// Two have one name, or there is more than a zip without its 64-bit extension holds.
pub fn write(entries: &[Entry<'_>]) -> Result<Vec<u8>, Error> {
    let mut names = BTreeSet::new();
    if let Some(twice) = entries.iter().find(|e| !names.insert(e.name)) {
        return Err(Error::new(format!("two entries are called {}", twice.name)));
    }
    let mut out = Vec::new();
    let mut central = Vec::new();
    for e in entries {
        let at = out.len();
        let name = e.name.as_bytes();
        let crc = crc32(e.data);
        let size = u32_of(e.data.len())?;
        // The extra field pads the data to its alignment: at least its own four-byte header and
        // the alignment it records.
        let align = alignment(e.name);
        let bare = at + 30 + name.len() + 6;
        let extra = 6 + (align - bare % align) % align;
        let header = |out: &mut Vec<u8>, central: bool| -> Result<(), Error> {
            put32(out, if central { CENTRAL } else { LOCAL });
            if central {
                put16(out, 0x0314); // made by: Unix, 2.0
            }
            put16(out, 10); // needed: 1.0, stored
            put16(out, 0); // flags
            put16(out, 0); // stored
            put16(out, 0); // time
            put16(out, DOS_DATE);
            put32(out, crc);
            put32(out, size);
            put32(out, size);
            put16(out, u16_of(name.len())?);
            put16(out, if central { 0 } else { u16_of(extra)? });
            Ok(())
        };
        header(&mut out, false)?;
        out.extend_from_slice(name);
        put16(&mut out, ALIGN_EXTRA_ID);
        put16(&mut out, u16_of(extra - 4)?);
        put16(&mut out, u16_of(align)?);
        out.resize(out.len() + extra - 6, 0);
        out.extend_from_slice(e.data);

        header(&mut central, true)?;
        put16(&mut central, 0); // comment
        put16(&mut central, 0); // disk
        put16(&mut central, 0); // internal attributes
        put32(&mut central, 0o100_644 << 16); // a regular file, rw-r--r--
        put32(&mut central, u32_of(at)?);
        central.extend_from_slice(name);
    }
    let directory = out.len();
    out.extend_from_slice(&central);
    put32(&mut out, END);
    put16(&mut out, 0);
    put16(&mut out, 0);
    put16(&mut out, u16_of(entries.len())?);
    put16(&mut out, u16_of(entries.len())?);
    put32(&mut out, u32_of(central.len())?);
    put32(&mut out, u32_of(directory)?);
    put16(&mut out, 0);
    u32_of(out.len())?;
    Ok(out)
}

/// One entry read back: its name, where its data starts, and the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read<'a> {
    /// Its name.
    pub name: &'a str,
    /// Where its data starts in the archive.
    pub offset: usize,
    /// Its bytes.
    pub data: &'a [u8],
}

/// The entries of an archive of stored entries, through its central directory, each checked
/// against its local header and its CRC.
///
/// # Errors
/// It is no such archive.
pub fn read(zip: &[u8]) -> Result<Vec<Read<'_>>, Error> {
    let bad = |why| Error::new(format!("the zip: {why}"));
    let Directory { mut at, end } = Directory::find(zip)?;
    let count = usize::from(get16(zip, end + 10).ok_or_else(|| bad("short end record"))?);
    let mut entries = Vec::new();
    for _ in 0..count {
        if get32(zip, at) != Some(CENTRAL) {
            return Err(bad("not a central directory header"));
        }
        let field = |off: usize| {
            get16(zip, at + off)
                .map(usize::from)
                .ok_or_else(|| bad("short header"))
        };
        if field(10)? != 0 {
            return Err(bad("a compressed entry"));
        }
        let crc = get32(zip, at + 16).ok_or_else(|| bad("short header"))?;
        let size = get32(zip, at + 24).ok_or_else(|| bad("short header"))? as usize;
        let (name_len, extra_len, comment_len) = (field(28)?, field(30)?, field(32)?);
        let local = get32(zip, at + 42).ok_or_else(|| bad("short header"))? as usize;
        let name = zip
            .get(at + 46..at + 46 + name_len)
            .and_then(|n| core::str::from_utf8(n).ok())
            .ok_or_else(|| bad("a name that is not UTF-8"))?;
        if get32(zip, local) != Some(LOCAL) {
            return Err(bad("not a local header"));
        }
        let local_name = usize::from(get16(zip, local + 26).ok_or_else(|| bad("short header"))?);
        let local_extra = usize::from(get16(zip, local + 28).ok_or_else(|| bad("short header"))?);
        let offset = local + 30 + local_name + local_extra;
        let data = zip
            .get(offset..offset + size)
            .ok_or_else(|| bad("data past the end"))?;
        if crc32(data) != crc {
            return Err(bad("a CRC that does not match"));
        }
        entries.push(Read { name, offset, data });
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(entries)
}

/// Where an archive's directory begins and ends: at its end there is only the record of that.
pub(crate) struct Directory {
    pub(crate) at: usize,
    pub(crate) end: usize,
}

impl Directory {
    pub(crate) fn find(zip: &[u8]) -> Result<Directory, Error> {
        let end = zip.len().checked_sub(22);
        let end = end.filter(|&at| get32(zip, at) == Some(END));
        let end = end.ok_or_else(|| Error::new("no zip, or one with a comment at its end"))?;
        let at = get32(zip, end + 16).and_then(|at| usize::try_from(at).ok());
        let at = at.filter(|&at| at <= end);
        let at = at.ok_or_else(|| Error::new("the zip: a directory after its end"))?;
        Ok(Directory { at, end })
    }
}

/// The record at an archive's end, saying that the directory begins at `at`.
#[cfg(feature = "sign")]
pub(crate) fn end_at(end: &[u8], at: u32) -> Vec<u8> {
    let mut end = end.to_vec();
    if let Some(place) = end.get_mut(16..20) {
        place.copy_from_slice(&at.to_le_bytes());
    }
    end
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn get16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn get32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests;
