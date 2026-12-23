//! What a library that was built says of itself, read from its ELF file (64-bit, little-endian; the
//! System V ABI's object file format and its supplement for AArch64): its name, what it needs, how
//! its segments are aligned, what it exports and what it leaves for others to define.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A library's own account.
#[derive(Clone, Debug)]
pub struct Built {
    /// The name it is loaded by.
    pub soname: Option<String>,
    /// The libraries it needs, by that name of theirs.
    pub needed: Vec<String>,
    /// `p_align` of every `PT_LOAD` segment.
    pub load_alignments: Vec<u64>,
    /// Defined functions and objects of global or weak binding in the dynamic symbol table.
    pub exported: BTreeSet<String>,
    /// Undefined symbols of the dynamic symbol table.
    pub undefined: BTreeSet<String>,
    /// The build id the linker gave it, in hexadecimal.
    pub build_id: Option<String>,
}

const EM_AARCH64: u16 = 183;
const ET_DYN: u16 = 3;
const PT_LOAD: u32 = 1;
const SHT_DYNAMIC: u32 = 6;
const SHT_NOTE: u32 = 7;
const SHT_DYNSYM: u32 = 11;
const NT_GNU_BUILD_ID: u32 = 3;
const DT_NEEDED: u64 = 1;
const DT_SONAME: u64 = 14;

fn bytes<const N: usize>(b: &[u8], at: u64) -> Result<[u8; N], String> {
    let at = usize::try_from(at).map_err(|_| "ELF: an offset beyond memory")?;
    let s = b
        .get(at..at.checked_add(N).ok_or("ELF: an offset beyond memory")?)
        .ok_or("ELF: cut short")?;
    let mut out = [0; N];
    out.copy_from_slice(s);
    Ok(out)
}

fn u16_at(b: &[u8], at: u64) -> Result<u16, String> {
    Ok(u16::from_le_bytes(bytes(b, at)?))
}

fn u32_at(b: &[u8], at: u64) -> Result<u32, String> {
    Ok(u32::from_le_bytes(bytes(b, at)?))
}

fn u64_at(b: &[u8], at: u64) -> Result<u64, String> {
    Ok(u64::from_le_bytes(bytes(b, at)?))
}

/// A section header's fields that matter here.
struct Section {
    kind: u32,
    offset: u64,
    size: u64,
    link: u32,
    entsize: u64,
}

/// A NUL-terminated name at `at` in a string table.
fn name(b: &[u8], table: &Section, at: u64) -> Result<String, String> {
    if at >= table.size {
        return Err("ELF: a name outside its string table".into());
    }
    let start = usize::try_from(table.offset + at).map_err(|_| "ELF: an offset beyond memory")?;
    let rest = b.get(start..).ok_or("ELF: a string table cut short")?;
    let len = rest
        .iter()
        .position(|&c| c == 0)
        .ok_or("ELF: a name without its end")?;
    Ok(String::from_utf8_lossy(&rest[..len]).into_owned())
}

/// The build id in a section of notes: GNU's, of its third kind.
fn build_id(b: &[u8], notes: &Section) -> Result<Option<String>, String> {
    let end = notes.offset.saturating_add(notes.size);
    let mut at = notes.offset;
    while at.saturating_add(12) <= end {
        let (name, size) = (u32_at(b, at)?, u32_at(b, at + 4)?);
        let id = at + 12 + u64::from(name).next_multiple_of(4);
        if u32_at(b, at + 8)? == NT_GNU_BUILD_ID
            && name == 4
            && &bytes::<4>(b, at + 12)? == b"GNU\0"
        {
            let id =
                (id..id + u64::from(size)).map(|at| Ok(format!("{:02x}", bytes::<1>(b, at)?[0])));
            return id.collect::<Result<String, String>>().map(Some);
        }
        at = id + u64::from(size).next_multiple_of(4);
    }
    Ok(None)
}

impl Built {
    /// Reads `elf`; an object that is not an arm64 shared library is refused in words.
    pub fn read(elf: &[u8]) -> Result<Built, String> {
        if elf.get(..4) != Some(b"\x7fELF") {
            return Err("not an ELF file".into());
        }
        if elf.get(4..6) != Some(&[2, 1]) {
            return Err("not a 64-bit little-endian ELF file".into());
        }
        if u16_at(elf, 16)? != ET_DYN {
            return Err("not a shared object".into());
        }
        let machine = u16_at(elf, 18)?;
        if machine != EM_AARCH64 {
            return Err(format!("for machine {machine}, not AArch64 ({EM_AARCH64})"));
        }
        let (phoff, phentsize, phnum) =
            (u64_at(elf, 0x20)?, u16_at(elf, 0x36)?, u16_at(elf, 0x38)?);
        let (shoff, shentsize, shnum) =
            (u64_at(elf, 0x28)?, u16_at(elf, 0x3a)?, u16_at(elf, 0x3c)?);

        let mut load_alignments = Vec::new();
        for i in 0..u64::from(phnum) {
            let ph = phoff + i * u64::from(phentsize);
            if u32_at(elf, ph)? == PT_LOAD {
                load_alignments.push(u64_at(elf, ph + 48)?);
            }
        }

        let mut sections = Vec::new();
        for i in 0..u64::from(shnum) {
            let sh = shoff + i * u64::from(shentsize);
            sections.push(Section {
                kind: u32_at(elf, sh + 4)?,
                offset: u64_at(elf, sh + 24)?,
                size: u64_at(elf, sh + 32)?,
                link: u32_at(elf, sh + 40)?,
                entsize: u64_at(elf, sh + 56)?,
            });
        }
        let linked = |s: &Section| {
            usize::try_from(s.link)
                .ok()
                .and_then(|i| sections.get(i))
                .ok_or_else(|| "ELF: a section linked to none".to_owned())
        };

        let mut soname = None;
        let mut needed = Vec::new();
        let dynamic = sections
            .iter()
            .find(|s| s.kind == SHT_DYNAMIC)
            .ok_or("no dynamic section")?;
        let strings = linked(dynamic)?;
        for i in 0..dynamic.size / 16 {
            let at = dynamic.offset + i * 16;
            let (tag, value) = (u64_at(elf, at)?, u64_at(elf, at + 8)?);
            match tag {
                0 => break,
                DT_NEEDED => needed.push(name(elf, strings, value)?),
                DT_SONAME => soname = Some(name(elf, strings, value)?),
                _ => {}
            }
        }

        let mut exported = BTreeSet::new();
        let mut undefined = BTreeSet::new();
        let symbols = sections
            .iter()
            .find(|s| s.kind == SHT_DYNSYM)
            .ok_or("no dynamic symbol table")?;
        let names = linked(symbols)?;
        let size = if symbols.entsize == 0 {
            24
        } else {
            symbols.entsize
        };
        // The first symbol is the null one.
        for i in 1..symbols.size / size {
            let at = symbols.offset + i * size;
            let symbol = name(elf, names, u64::from(u32_at(elf, at)?))?;
            let info = bytes::<1>(elf, at + 4)?[0];
            let section = u16_at(elf, at + 6)?;
            let (binding, kind) = (info >> 4, info & 0xf);
            if section == 0 {
                undefined.insert(symbol);
            } else if matches!(binding, 1 | 2) && matches!(kind, 1 | 2) {
                exported.insert(symbol);
            }
        }
        let mut id = None;
        for notes in sections.iter().filter(|s| s.kind == SHT_NOTE) {
            id = id.or(build_id(elf, notes)?);
        }
        Ok(Built {
            soname,
            needed,
            load_alignments,
            exported,
            undefined,
            build_id: id,
        })
    }
}
