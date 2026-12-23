//! A pool of strings, each there once and named by its place (`ResStringPool`).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::bytes::{Bytes, chunk};
use crate::error::Error;

/// The strings, in the order they came.
#[derive(Debug, Default)]
pub(crate) struct Pool {
    strings: Vec<String>,
    places: BTreeMap<String, u32>,
}

impl Pool {
    /// The place of `string`, which is put there if it is not yet.
    pub(crate) fn place(&mut self, string: &str) -> u32 {
        if let Some(&at) = self.places.get(string) {
            return at;
        }
        self.push(string)
    }

    /// Puts `string` at the end, even if it is there already.
    pub(crate) fn push(&mut self, string: &str) -> u32 {
        let at = u32::try_from(self.strings.len()).unwrap_or(u32::MAX);
        self.strings.push(string.into());
        self.places.entry(string.into()).or_insert(at);
        at
    }

    /// The pool as a chunk, its strings in UTF-8, or in UTF-16 with `wide`.
    ///
    /// # Errors
    /// A string is longer than the format can say.
    pub(crate) fn chunk(&self, wide: bool) -> Result<Vec<u8>, Error> {
        let mut places = Vec::new();
        let mut data = Vec::new();
        for string in &self.strings {
            places.u32(data.len());
            let units = string.encode_utf16().count();
            if units > 0x7fff || string.len() > 0x7fff {
                let start: String = string.chars().take(20).collect();
                let why = format!("a text of {units} characters is too long: `{start}…`");
                return Err(Error::new(why));
            }
            if wide {
                data.u16(units);
                for unit in string.encode_utf16() {
                    data.u16(unit);
                }
                data.u16(0u16);
            } else {
                // Its length in UTF-16, and in bytes; each in two bytes if it is over 127.
                for length in [units, string.len()] {
                    if length > 0x7f {
                        data.push(0x80 | (length >> 8) as u8);
                    }
                    data.push(length as u8);
                }
                data.extend_from_slice(string.as_bytes());
                data.push(0);
            }
        }
        data.pad(4);
        const HEADER: usize = 28;
        let mut header = Vec::new();
        header.u32(self.strings.len());
        // No styles; in UTF-8 or not; where the strings begin; where the styles would.
        header.u32(0u32);
        header.u32(if wide { 0u32 } else { 1 << 8 });
        header.u32(HEADER + places.len());
        header.u32(0u32);
        Ok(chunk(1, &header, &[&places, &data]))
    }
}
