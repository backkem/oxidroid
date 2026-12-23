//! Numbers put into bytes, little-endian, and the chunks everything here is made of.

use alloc::vec::Vec;

/// Bytes written at the end. A number is given as it is at hand; one that is too large for its room is written
/// as the largest: what is counted here is far below it, and a file that long is refused by the zip.
pub(crate) trait Bytes {
    fn u16(&mut self, n: impl TryInto<u16>);
    fn u32(&mut self, n: impl TryInto<u32>);
    #[cfg(feature = "sign")]
    fn u64(&mut self, n: usize);
    /// These bytes after their count, in four.
    #[cfg(feature = "sign")]
    fn counted(&mut self, bytes: &[u8]);
    /// Zeros until the length is a multiple of `to`.
    fn pad(&mut self, to: usize);
}

impl Bytes for Vec<u8> {
    fn u16(&mut self, n: impl TryInto<u16>) {
        self.extend(n.try_into().unwrap_or(u16::MAX).to_le_bytes());
    }

    fn u32(&mut self, n: impl TryInto<u32>) {
        self.extend(n.try_into().unwrap_or(u32::MAX).to_le_bytes());
    }

    #[cfg(feature = "sign")]
    fn u64(&mut self, n: usize) {
        self.extend((n as u64).to_le_bytes());
    }

    #[cfg(feature = "sign")]
    fn counted(&mut self, bytes: &[u8]) {
        self.u32(bytes.len());
        self.extend_from_slice(bytes);
    }

    fn pad(&mut self, to: usize) {
        self.resize(self.len().next_multiple_of(to), 0);
    }
}

/// A chunk (`ResChunk_header`): its kind, the length of its header, its whole length, the rest of the header,
/// and what is in it.
pub(crate) fn chunk(kind: u16, header: &[u8], parts: &[&[u8]]) -> Vec<u8> {
    let long: usize = parts.iter().map(|p| p.len()).sum();
    let mut out = Vec::with_capacity(8 + header.len() + long);
    out.u16(kind);
    out.u16(8 + header.len());
    out.u32(8 + header.len() + long);
    out.extend_from_slice(header);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}
