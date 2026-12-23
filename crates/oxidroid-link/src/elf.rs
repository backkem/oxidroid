//! A stub written as an ELF file: 64-bit, little-endian, for AArch64 (the System V ABI's object file
//! format, and its supplement for the processor).

use alloc::vec;
use alloc::vec::Vec;

use crate::list::{Kind, Library};

/// A static library with nothing in it, as `ar` writes one.
///
/// Rust's `std` asks the linker for the unwinder as a library of its own, `-lunwind`; Android's `libc.so`
/// holds the unwinder itself, so this stands in its place.
pub const EMPTY_ARCHIVE: &[u8] = b"!<arch>\n";

const HEADER: u16 = 64;
const SECTION: u16 = 64;
const SYMBOL: u64 = 24;

/// The sections' names, one after another as in the file.
const SECTION_NAMES: &[u8] = b"\0.dynstr\0.dynsym\0.dynamic\0.text\0.shstrtab\0";
/// The section the others' strings are in, the one the symbols are said to be in, and the one that
/// holds the sections' names, by their order in the file.
const DYNSTR: u32 = 1;
const TEXT: u16 = 4;
const NAMES: u16 = 5;

/// A section's header, in the order of its fields in the file but for the address, which is 0.
struct Section {
    name: u32,
    kind: u32,
    flags: u64,
    place: (u64, u64),
    link: u32,
    info: u32,
    align: u64,
    entry: u64,
}

impl Library {
    /// The library's stub for an app whose least API level is `level`: its name, and the symbols that are
    /// there from that level or before.
    pub fn stub(&self, level: u32) -> Vec<u8> {
        // The strings: the empty one, the library's name, the symbols'.
        let mut strings = vec![0u8];
        let mut string = |s: &str| {
            let at = u32::try_from(strings.len()).unwrap_or(u32::MAX);
            strings.extend_from_slice(s.as_bytes());
            strings.push(0);
            at
        };
        let soname = string(&self.soname);
        // The first symbol is the empty one.
        let mut symbols = vec![0u8; 24];
        for s in self.symbols.iter().filter(|s| s.since <= level) {
            let kind = match s.kind {
                Kind::Variable => 1,
                Kind::Function => 2,
            };
            symbols.extend(string(&s.name).to_le_bytes());
            // Global, of default visibility, at the start of the section that would hold it.
            symbols.extend([(1 << 4) | kind, 0]);
            symbols.extend(TEXT.to_le_bytes());
            symbols.extend([0; 16]);
        }
        // The name (DT_SONAME), and the end.
        let mut dynamic = Vec::new();
        for word in [14, u64::from(soname), 0, 0] {
            dynamic.extend(word.to_le_bytes());
        }

        let mut file = vec![0u8; usize::from(HEADER)];
        let mut put = |bytes: &[u8]| {
            file.resize(file.len().next_multiple_of(8), 0);
            let at = file.len();
            file.extend_from_slice(bytes);
            (at as u64, bytes.len() as u64)
        };
        let strings = put(&strings);
        let symbols = put(&symbols);
        let dynamic = put(&dynamic);
        let names = put(SECTION_NAMES);
        let (end, _) = put(&[]);

        const WRITE: u64 = 1;
        const ALLOC: u64 = 2;
        const EXECUTE: u64 = 4;
        let section = |name, kind, flags, place| Section {
            name,
            kind,
            flags,
            place,
            link: 0,
            info: 0,
            align: 1,
            entry: 0,
        };
        let sections = [
            Section {
                align: 0,
                ..section(0, 0, 0, (0, 0))
            },
            section(1, 3, ALLOC, strings),
            Section {
                link: DYNSTR,
                // The first symbol that is global.
                info: 1,
                align: 8,
                entry: SYMBOL,
                ..section(9, 11, ALLOC, symbols)
            },
            Section {
                link: DYNSTR,
                align: 8,
                entry: 16,
                ..section(17, 6, ALLOC | WRITE, dynamic)
            },
            // Of a kind that takes no room in the file.
            section(26, 8, ALLOC | EXECUTE, (end, 0)),
            section(32, 3, 0, names),
        ];
        for s in &sections {
            file.extend(s.name.to_le_bytes());
            file.extend(s.kind.to_le_bytes());
            for long in [s.flags, 0, s.place.0, s.place.1] {
                file.extend(long.to_le_bytes());
            }
            file.extend(s.link.to_le_bytes());
            file.extend(s.info.to_le_bytes());
            file.extend(s.align.to_le_bytes());
            file.extend(s.entry.to_le_bytes());
        }

        // 64-bit, little-endian, of version 1.
        let mut header = Vec::from(*b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0");
        // A shared object, for AArch64, of version 1.
        header.extend(3u16.to_le_bytes());
        header.extend(183u16.to_le_bytes());
        header.extend(1u32.to_le_bytes());
        // Nowhere to start and no segments: it is linked against, and never loaded.
        for long in [0, 0, end] {
            header.extend(long.to_le_bytes());
        }
        header.extend(0u32.to_le_bytes());
        for half in [HEADER, 0, 0, SECTION, sections.len() as u16, NAMES] {
            header.extend(half.to_le_bytes());
        }
        file.splice(..usize::from(HEADER), header);
        file
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::SECTION_NAMES;
    use crate::built::Built;
    use crate::list::Library;

    #[test]
    fn the_sections_names_are_where_they_are_said_to_be() {
        for (at, name) in [
            (1, ".dynstr"),
            (9, ".dynsym"),
            (17, ".dynamic"),
            (26, ".text"),
            (32, ".shstrtab"),
        ] {
            assert!(SECTION_NAMES[at..].starts_with(name.as_bytes()), "{name}");
            assert_eq!(SECTION_NAMES[at + name.len()], 0, "{name}");
        }
    }

    #[test]
    fn a_stub_says_its_name_and_the_symbols_of_its_level() {
        let l = Library::parse("libx.so", "a\nb 34\nc 35\nd var\n").unwrap();
        for (level, want) in [(33, "ad"), (34, "abd"), (35, "abcd")] {
            let read = Built::read(&l.stub(level)).unwrap();
            assert_eq!(read.soname.as_deref(), Some("libx.so"));
            assert!(read.needed.is_empty() && read.undefined.is_empty());
            let have: String = read.exported.iter().map(String::as_str).collect();
            assert_eq!(have, want, "at {level}");
        }
    }
}
