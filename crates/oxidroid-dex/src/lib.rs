//! A DEX file written from a description of its classes and their bytecode, with no Java and no
//! dexer: enough of the format ("Dalvik executable format" in Android's documentation) for
//! classes with fields, static, instance and native methods, and code that tries and catches.
//!
//! What ART's file verifier (`DexFileVerifier`) asks of a file, this writes: the header's
//! Adler-32 checksum and SHA-1 signature; the string, type, proto, field and method tables
//! sorted as the format orders them (strings by their UTF-16 code units, the others by their
//! parts' indices) and free of duplicates; a class after any class of the file it extends or
//! implements; each class's fields and methods sorted by index in its class data, direct methods
//! (static, private, constructors) apart from virtual ones; items aligned, padding zero, and a
//! map of every section in the order of its offset. What the method verifier asks of the code
//! (types of registers, a constructor that calls its superclass's) is the caller's.
//!
//! The same classes give the same bytes, whatever order their fields and methods are given in:
//! everything written is sorted first. Nothing in the file depends on the machine.

#![no_std]

extern crate alloc;

pub mod forwarders;
mod hash;
mod insn;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

pub use hash::{adler32, sha1};
pub use insn::{BinOp, Cmp, Insn, Invoke, Kind, Label, LitOp, Value};

use insn::{Indices, Ref};

/// Access flags (`access_flags` in the format).
pub mod access {
    /// `public`.
    pub const PUBLIC: u32 = 0x1;
    /// `private`.
    pub const PRIVATE: u32 = 0x2;
    /// `protected`.
    pub const PROTECTED: u32 = 0x4;
    /// `static`.
    pub const STATIC: u32 = 0x8;
    /// `final`.
    pub const FINAL: u32 = 0x10;
    /// `synchronized` (a method).
    pub const SYNCHRONIZED: u32 = 0x20;
    /// `volatile` (a field).
    pub const VOLATILE: u32 = 0x40;
    /// A bridge method, which the compiler adds (a method; the same bit as [`VOLATILE`]).
    pub const BRIDGE: u32 = 0x40;
    /// `native` (a method): it has no code.
    pub const NATIVE: u32 = 0x100;
    /// An interface (a class).
    pub const INTERFACE: u32 = 0x200;
    /// `abstract`: no code (a method).
    pub const ABSTRACT: u32 = 0x400;
    /// Not in the source.
    pub const SYNTHETIC: u32 = 0x1000;
    /// A constructor or class initializer (`<init>`, `<clinit>`).
    pub const CONSTRUCTOR: u32 = 0x1_0000;
}

/// The format's version [`write`](fn@write) writes: 035, read by every ART.
pub const MAGIC: [u8; 8] = *b"dex\n035\0";

/// A version of the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Version {
    /// 035, read by every ART: no code in an interface but its `<clinit>`.
    V035,
    /// 037 (Android 7.0): the same layout; an interface may have default methods with code.
    V037,
}

impl Version {
    /// The header's first eight bytes.
    pub fn magic(self) -> [u8; 8] {
        match self {
            Self::V035 => MAGIC,
            Self::V037 => *b"dex\n037\0",
        }
    }
}

/// What cannot be written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A register above what the instruction's format holds (15 for most with two registers).
    RegisterTooLarge,
    /// A table grew past what an instruction's 16-bit index reaches.
    IndexTooLarge,
    /// A conditional branch further than 32,767 code units.
    BranchTooFar,
    /// More than five arguments, or one above register 15, in registers that are not
    /// consecutive.
    Arguments,
    /// A label branched to or named by a try that the code does not place.
    NoLabel(Label),
    /// A label placed twice.
    LabelTwice(Label),
    /// A try that is empty, ends before it starts, catches nothing or overlaps another.
    BadTry,
    /// Not a type descriptor (`I`, `Ljava/lang/String;`, `[B`, ...).
    BadDescriptor(String),
    /// A class defined twice, or one that extends itself through classes of the file.
    BadClasses(String),
    /// A method with code that is native or abstract, or without code that is neither.
    BadMethod(String),
    /// A method with fewer registers than its arguments take.
    TooFewRegisters(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RegisterTooLarge => write!(f, "a register too large for its instruction"),
            Self::IndexTooLarge => write!(f, "more than 65,536 of a kind of reference"),
            Self::BranchTooFar => write!(f, "a conditional branch too far"),
            Self::Arguments => write!(f, "arguments neither a short list nor a range"),
            Self::NoLabel(l) => write!(f, "label {} not placed", l.0),
            Self::LabelTwice(l) => write!(f, "label {} placed twice", l.0),
            Self::BadTry => write!(f, "a try block that is empty, unordered or catches nothing"),
            Self::BadDescriptor(d) => write!(f, "not a type descriptor: {d:?}"),
            Self::BadClasses(c) => write!(f, "class {c} defined twice or in a cycle"),
            Self::BadMethod(m) => write!(f, "method {m}: code and flags disagree"),
            Self::TooFewRegisters(m) => write!(f, "method {m}: fewer registers than arguments"),
        }
    }
}

/// A method's prototype: what it returns and takes, as type descriptors.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Proto {
    /// The return type (`V` for none).
    pub ret: String,
    /// The parameters' types, `this` not among them.
    pub params: Vec<String>,
}

impl Proto {
    /// A prototype from descriptors.
    pub fn new(ret: &str, params: &[&str]) -> Self {
        Self {
            ret: ret.into(),
            params: params.iter().map(|&p| p.into()).collect(),
        }
    }

    /// The short form the format keeps beside it: one character per type, `L` for references.
    pub fn shorty(&self) -> String {
        core::iter::once(&self.ret)
            .chain(&self.params)
            .map(|t| match t.as_bytes().first() {
                Some(b'L' | b'[') => 'L',
                Some(&c) => char::from(c),
                None => '?',
            })
            .collect()
    }

    /// The registers the parameters take: two for `long` and `double`.
    pub fn words(&self) -> usize {
        self.params
            .iter()
            .map(|p| if p == "J" || p == "D" { 2 } else { 1 })
            .sum()
    }
}

/// A field, named by its class, its name and its type.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FieldRef {
    /// The class's descriptor.
    pub class: String,
    /// The name.
    pub name: String,
    /// The type's descriptor.
    pub ty: String,
}

impl FieldRef {
    /// A field reference.
    pub fn new(class: &str, name: &str, ty: &str) -> Self {
        Self {
            class: class.into(),
            name: name.into(),
            ty: ty.into(),
        }
    }
}

/// A method, named by its class, its name and its prototype.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MethodRef {
    /// The class's descriptor.
    pub class: String,
    /// The name.
    pub name: String,
    /// The prototype.
    pub proto: Proto,
}

impl MethodRef {
    /// A method reference.
    pub fn new(class: &str, name: &str, ret: &str, params: &[&str]) -> Self {
        Self {
            class: class.into(),
            name: name.into(),
            proto: Proto::new(ret, params),
        }
    }
}

/// A field a class defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The name.
    pub name: String,
    /// The type's descriptor.
    pub ty: String,
    /// Its access flags; [`access::STATIC`] makes it a static field.
    pub access: u32,
}

/// A range of code and where what it throws goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Try {
    /// Its first instruction.
    pub start: Label,
    /// The instruction after its last.
    pub end: Label,
    /// Handlers by exception class, in the order they are tried.
    pub catches: Vec<(String, Label)>,
    /// The handler for anything else.
    pub catch_all: Option<Label>,
}

/// A method's code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// Registers in all: the locals, then the arguments (`this` first) in the last ones.
    pub registers: u16,
    /// The instructions.
    pub insns: Vec<Insn>,
    /// Its try blocks.
    pub tries: Vec<Try>,
}

/// A method a class defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Method {
    /// The name (`<init>` for a constructor).
    pub name: String,
    /// The prototype.
    pub proto: Proto,
    /// Its access flags.
    pub access: u32,
    /// Its code: `None` for a native or abstract method, which has none.
    pub code: Option<Code>,
}

impl Method {
    fn direct(&self) -> bool {
        self.access & (access::STATIC | access::PRIVATE | access::CONSTRUCTOR) != 0
    }
}

/// A class the file defines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Class {
    /// Its descriptor (`Lcom/example/Hello;`).
    pub name: String,
    /// Its access flags.
    pub access: u32,
    /// What it extends: `Some("Ljava/lang/Object;")` for most, `None` for `Object` only.
    pub superclass: Option<String>,
    /// What it implements.
    pub interfaces: Vec<String>,
    /// Its fields, static and instance.
    pub fields: Vec<Field>,
    /// Its methods.
    pub methods: Vec<Method>,
}

impl Class {
    /// A class with no interfaces, fields or methods yet.
    pub fn new(name: &str, access: u32, superclass: &str) -> Self {
        Self {
            name: name.into(),
            access,
            superclass: Some(superclass.into()),
            interfaces: Vec::new(),
            fields: Vec::new(),
            methods: Vec::new(),
        }
    }

    /// The reference to one of its methods.
    pub fn method_ref(&self, m: &Method) -> MethodRef {
        MethodRef {
            class: self.name.clone(),
            name: m.name.clone(),
            proto: m.proto.clone(),
        }
    }

    fn field_ref(&self, f: &Field) -> FieldRef {
        FieldRef::new(&self.name, &f.name, &f.ty)
    }
}

/// Orders strings as the format does: by their UTF-16 code units.
fn utf16_order(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// A string as the format stores it (`string_data_item`): its length in UTF-16 code units
/// (ULEB128), then modified UTF-8: NUL as two bytes, each half of a surrogate pair as three,
/// then a terminating NUL.
pub fn string_data(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    uleb(&mut out, s.encode_utf16().count() as u32);
    for u in s.encode_utf16() {
        match u {
            1..=0x7f => out.push(u as u8),
            0 | 0x80..=0x7ff => out.extend([0xc0 | (u >> 6) as u8, 0x80 | (u & 0x3f) as u8]),
            _ => out.extend([
                0xe0 | (u >> 12) as u8,
                0x80 | ((u >> 6) & 0x3f) as u8,
                0x80 | (u & 0x3f) as u8,
            ]),
        }
    }
    out.push(0);
    out
}

fn uleb(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn sleb(out: &mut Vec<u8>, mut v: i32) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        let done = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
        out.push(if done { b } else { b | 0x80 });
        if done {
            return;
        }
    }
}

fn check_descriptor(d: &str) -> Result<(), Error> {
    let body = d.trim_start_matches('[');
    let ok = match body.as_bytes() {
        [b'Z' | b'B' | b'S' | b'C' | b'I' | b'J' | b'F' | b'D'] => true,
        [b'V'] => body.len() == d.len(),
        [b'L', mid @ .., b';'] => {
            !mid.is_empty() && !mid.iter().any(|&c| matches!(c, b';' | b'.' | b'[' | b' '))
        }
        _ => false,
    } && d.len() - body.len() <= 255;
    if ok {
        Ok(())
    } else {
        Err(Error::BadDescriptor(d.into()))
    }
}

/// The file's tables: every string, type, prototype, field and method, sorted.
struct Tables {
    strings: Vec<String>,
    types: Vec<String>,
    protos: Vec<Proto>,
    fields: Vec<FieldRef>,
    methods: Vec<MethodRef>,
    string_ix: BTreeMap<String, u32>,
    proto_ix: BTreeMap<Proto, u32>,
    field_ix: BTreeMap<FieldRef, u32>,
    method_ix: BTreeMap<MethodRef, u32>,
}

impl Indices for Tables {
    fn string(&self, s: &str) -> u32 {
        self.string_ix[s]
    }
    fn ty(&self, t: &str) -> u32 {
        // Types are sorted as their strings are, so a binary search over them finds it.
        self.types
            .binary_search_by(|x| utf16_order(x, t))
            .map(|i| i as u32)
            .unwrap_or(u32::MAX)
    }
    fn field(&self, f: &FieldRef) -> u32 {
        self.field_ix[f]
    }
    fn method(&self, m: &MethodRef) -> u32 {
        self.method_ix[m]
    }
}

impl Tables {
    fn new(classes: &[Class]) -> Result<Self, Error> {
        let mut strings = BTreeMap::<String, ()>::new();
        let mut types = BTreeMap::<String, ()>::new();
        let mut protos = BTreeMap::<Proto, ()>::new();
        let mut fields = BTreeMap::<FieldRef, ()>::new();
        let mut methods = BTreeMap::<MethodRef, ()>::new();
        let mut ty = |t: &str| -> Result<(), Error> {
            check_descriptor(t)?;
            types.insert(t.into(), ());
            Ok(())
        };
        let mut proto = |p: &Proto, ty: &mut dyn FnMut(&str) -> Result<(), Error>| {
            ty(&p.ret)?;
            for q in &p.params {
                ty(q)?;
            }
            protos.insert(p.clone(), ());
            Ok::<(), Error>(())
        };
        for c in classes {
            ty(&c.name)?;
            for s in c.superclass.iter().chain(&c.interfaces) {
                ty(s)?;
            }
            for f in &c.fields {
                fields.insert(c.field_ref(f), ());
            }
            for m in &c.methods {
                methods.insert(c.method_ref(m), ());
                for i in m.code.iter().flat_map(|c| &c.insns) {
                    match i.refs() {
                        Some(Ref::String(s)) => {
                            strings.insert(s.into(), ());
                        }
                        Some(Ref::Type(t)) => ty(t)?,
                        Some(Ref::Field(f)) => {
                            fields.insert(f.clone(), ());
                        }
                        Some(Ref::Method(m)) => {
                            methods.insert(m.clone(), ());
                        }
                        None => {}
                    }
                }
                for t in m.code.iter().flat_map(|c| &c.tries) {
                    for (e, _) in &t.catches {
                        ty(e)?;
                    }
                }
            }
        }
        for f in fields.keys() {
            ty(&f.class)?;
            ty(&f.ty)?;
            strings.insert(f.name.clone(), ());
        }
        for m in methods.keys() {
            ty(&m.class)?;
            proto(&m.proto, &mut ty)?;
            strings.insert(m.name.clone(), ());
        }
        for p in protos.keys() {
            strings.insert(p.shorty(), ());
        }
        for t in types.keys() {
            strings.insert(t.clone(), ());
        }

        let mut strings: Vec<String> = strings.into_keys().collect();
        strings.sort_by(|a, b| utf16_order(a, b));
        let mut types: Vec<String> = types.into_keys().collect();
        types.sort_by(|a, b| utf16_order(a, b));
        let string_ix: BTreeMap<String, u32> = strings
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), i as u32))
            .collect();
        let mut t = Self {
            strings,
            types,
            protos: Vec::new(),
            fields: Vec::new(),
            methods: Vec::new(),
            string_ix,
            proto_ix: BTreeMap::new(),
            field_ix: BTreeMap::new(),
            method_ix: BTreeMap::new(),
        };
        if t.strings.len() > 1 << 16 || t.types.len() > 1 << 16 {
            return Err(Error::IndexTooLarge);
        }

        let mut protos: Vec<Proto> = protos.into_keys().collect();
        protos.sort_by_key(|p| t.proto_key(p));
        let mut fields: Vec<FieldRef> = fields.into_keys().collect();
        fields.sort_by_key(|f| (t.ty(&f.class), t.string(&f.name), t.ty(&f.ty)));
        t.proto_ix = protos
            .iter()
            .enumerate()
            .map(|(i, p)| (p.clone(), i as u32))
            .collect();
        let mut methods: Vec<MethodRef> = methods.into_keys().collect();
        methods.sort_by_key(|m| (t.ty(&m.class), t.string(&m.name), t.proto_ix[&m.proto]));
        t.field_ix = fields
            .iter()
            .enumerate()
            .map(|(i, f)| (f.clone(), i as u32))
            .collect();
        t.method_ix = methods
            .iter()
            .enumerate()
            .map(|(i, m)| (m.clone(), i as u32))
            .collect();
        t.protos = protos;
        t.fields = fields;
        t.methods = methods;
        Ok(t)
    }

    fn proto_key(&self, p: &Proto) -> (u32, Vec<u32>) {
        (
            self.ty(&p.ret),
            p.params.iter().map(|q| self.ty(q)).collect(),
        )
    }

    fn type_list(&self, types: &[String]) -> Vec<u16> {
        types.iter().map(|t| self.ty(t) as u16).collect()
    }
}

/// The classes in an order the format accepts: each after those of the file it extends or
/// implements, otherwise as given.
fn class_order(classes: &[Class]) -> Result<Vec<&Class>, Error> {
    let mut by_name = BTreeMap::new();
    for c in classes {
        if by_name.insert(c.name.as_str(), c).is_some() {
            return Err(Error::BadClasses(c.name.clone()));
        }
    }
    let mut placed: Vec<&Class> = Vec::new();
    while placed.len() < classes.len() {
        let next = classes.iter().find(|c| {
            !placed.iter().any(|p| p.name == c.name)
                && c.superclass.iter().chain(&c.interfaces).all(|s| {
                    !by_name.contains_key(s.as_str()) || placed.iter().any(|p| &p.name == s)
                })
        });
        match next {
            Some(c) => placed.push(c),
            None => {
                let left = classes
                    .iter()
                    .find(|c| !placed.iter().any(|p| p.name == c.name))
                    .map_or_else(String::new, |c| c.name.clone());
                return Err(Error::BadClasses(left));
            }
        }
    }
    Ok(placed)
}

fn align4(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend(v.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend(v.to_le_bytes());
}

fn set_u32(out: &mut [u8], at: usize, v: u32) {
    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// A method's `code_item`.
fn code_item(
    class: &Class,
    m: &Method,
    code: &Code,
    tables: &Tables,
    out: &mut Vec<u8>,
) -> Result<(), Error> {
    let what = || alloc::format!("{}.{}", class.name, m.name);
    let ins = m.proto.words() + usize::from(m.access & access::STATIC == 0);
    if usize::from(code.registers) < ins {
        return Err(Error::TooFewRegisters(what()));
    }
    let mut labels = BTreeMap::new();
    let mut at = 0u32;
    for i in &code.insns {
        if let Insn::Label(l) = i
            && labels.insert(*l, at).is_some()
        {
            return Err(Error::LabelTwice(*l));
        }
        at += i.units();
    }
    let label = |l: Label| labels.get(&l).copied().ok_or(Error::NoLabel(l));
    let mut units = Vec::new();
    let mut at = 0u32;
    for i in &code.insns {
        i.encode(at, &label, tables, &mut units)?;
        at += i.units();
    }
    let outs = code.insns.iter().map(Insn::outs).max().unwrap_or(0);

    // Tries, in order of their start, and one handler list each.
    let mut tries = Vec::new();
    for t in &code.tries {
        let (start, end) = (label(t.start)?, label(t.end)?);
        if end <= start || (t.catches.is_empty() && t.catch_all.is_none()) {
            return Err(Error::BadTry);
        }
        tries.push((start, end, t));
    }
    tries.sort_by_key(|t| t.0);
    if tries.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(Error::BadTry);
    }
    let mut handlers = Vec::new();
    uleb(&mut handlers, tries.len() as u32);
    let mut try_items = Vec::new();
    for (start, end, t) in &tries {
        let off = u16::try_from(handlers.len()).map_err(|_| Error::BadTry)?;
        let n = t.catches.len() as i32;
        sleb(&mut handlers, if t.catch_all.is_some() { -n } else { n });
        for (e, l) in &t.catches {
            uleb(&mut handlers, tables.ty(e));
            uleb(&mut handlers, label(*l)?);
        }
        if let Some(l) = t.catch_all {
            uleb(&mut handlers, label(l)?);
        }
        put_u32(&mut try_items, *start);
        put_u16(
            &mut try_items,
            u16::try_from(end - start).map_err(|_| Error::BadTry)?,
        );
        put_u16(&mut try_items, off);
    }

    put_u16(out, code.registers);
    put_u16(out, ins as u16);
    put_u16(out, outs as u16);
    put_u16(out, tries.len() as u16);
    put_u32(out, 0); // debug_info_off: none
    put_u32(out, units.len() as u32);
    for u in &units {
        put_u16(out, *u);
    }
    if !tries.is_empty() {
        if units.len() % 2 == 1 {
            put_u16(out, 0);
        }
        out.extend(try_items);
        out.extend(handlers);
    }
    Ok(())
}

/// The file for `classes`, version 035.
pub fn write(classes: &[Class]) -> Result<Vec<u8>, Error> {
    write_version(classes, Version::V035)
}

/// The file for `classes` in `version`: only the magic differs, the layout is the same. Whether
/// the classes need the version (an interface with a default method needs 037) is ART's to check.
pub fn write_version(classes: &[Class], version: Version) -> Result<Vec<u8>, Error> {
    let order = class_order(classes)?;
    for c in &order {
        for m in &c.methods {
            let bodiless = m.access & (access::NATIVE | access::ABSTRACT) != 0;
            if bodiless == m.code.is_some() {
                return Err(Error::BadMethod(alloc::format!("{}.{}", c.name, m.name)));
            }
        }
    }
    let t = Tables::new(classes)?;

    const HEADER: usize = 0x70;
    let string_ids = HEADER;
    let type_ids = string_ids + 4 * t.strings.len();
    let proto_ids = type_ids + 4 * t.types.len();
    let field_ids = proto_ids + 12 * t.protos.len();
    let method_ids = field_ids + 8 * t.fields.len();
    let class_defs = method_ids + 8 * t.methods.len();
    let data = class_defs + 32 * order.len();

    let mut out = vec![0u8; data];
    let mut map: Vec<(u16, u32, u32)> = vec![(0x0000, 1, 0)];
    let section = |map: &mut Vec<(u16, u32, u32)>, kind: u16, n: usize, at: usize| {
        if n > 0 {
            map.push((kind, n as u32, at as u32));
        }
    };
    section(&mut map, 0x0001, t.strings.len(), string_ids);
    section(&mut map, 0x0002, t.types.len(), type_ids);
    section(&mut map, 0x0003, t.protos.len(), proto_ids);
    section(&mut map, 0x0004, t.fields.len(), field_ids);
    section(&mut map, 0x0005, t.methods.len(), method_ids);
    section(&mut map, 0x0006, order.len(), class_defs);

    // Code items, in class and method order.
    let mut code_offs = BTreeMap::new();
    let code_start = out.len();
    let mut n_code = 0;
    for c in &order {
        let mut ms: Vec<&Method> = c.methods.iter().collect();
        ms.sort_by_key(|m| t.method_ix[&c.method_ref(m)]);
        for m in ms {
            if let Some(code) = &m.code {
                align4(&mut out);
                code_offs.insert(c.method_ref(m), out.len() as u32);
                code_item(c, m, code, &t, &mut out)?;
                n_code += 1;
            }
        }
    }
    section(&mut map, 0x2001, n_code, code_start);

    // Type lists: parameters and interfaces, each list once.
    let mut lists: BTreeMap<Vec<u16>, u32> = BTreeMap::new();
    let mut wanted: Vec<Vec<u16>> = t
        .protos
        .iter()
        .map(|p| t.type_list(&p.params))
        .chain(order.iter().map(|c| t.type_list(&c.interfaces)))
        .filter(|l| !l.is_empty())
        .collect();
    wanted.sort();
    wanted.dedup();
    if !wanted.is_empty() {
        align4(&mut out);
    }
    let lists_start = out.len();
    for l in &wanted {
        align4(&mut out);
        lists.insert(l.clone(), out.len() as u32);
        put_u32(&mut out, l.len() as u32);
        for x in l {
            put_u16(&mut out, *x);
        }
    }
    section(&mut map, 0x1001, wanted.len(), lists_start);
    let list_off = |l: Vec<u16>| if l.is_empty() { 0 } else { lists[&l] };

    // String data, in string order, and the string ids.
    let strings_start = out.len();
    for (i, s) in t.strings.iter().enumerate() {
        let here = out.len() as u32;
        set_u32(&mut out, string_ids + 4 * i, here);
        out.extend(string_data(s));
    }
    section(&mut map, 0x2002, t.strings.len(), strings_start);

    // Class data.
    let class_data_start = out.len();
    let mut class_data_offs = Vec::new();
    for c in &order {
        class_data_offs.push(out.len() as u32);
        let mut sfields: Vec<(u32, u32)> = Vec::new();
        let mut ifields: Vec<(u32, u32)> = Vec::new();
        for f in &c.fields {
            let e = (t.field_ix[&c.field_ref(f)], f.access);
            if f.access & access::STATIC != 0 {
                sfields.push(e);
            } else {
                ifields.push(e);
            }
        }
        let mut direct: Vec<(u32, u32, u32)> = Vec::new();
        let mut virtual_: Vec<(u32, u32, u32)> = Vec::new();
        for m in &c.methods {
            let r = c.method_ref(m);
            let e = (
                t.method_ix[&r],
                m.access,
                code_offs.get(&r).copied().unwrap_or(0),
            );
            if m.direct() {
                direct.push(e);
            } else {
                virtual_.push(e);
            }
        }
        for v in [&mut sfields, &mut ifields] {
            v.sort();
        }
        for v in [&mut direct, &mut virtual_] {
            v.sort();
        }
        for n in [sfields.len(), ifields.len(), direct.len(), virtual_.len()] {
            uleb(&mut out, n as u32);
        }
        for fs in [&sfields, &ifields] {
            let mut prev = 0;
            for &(ix, acc) in fs.iter() {
                uleb(&mut out, ix - prev);
                uleb(&mut out, acc);
                prev = ix;
            }
        }
        for ms in [&direct, &virtual_] {
            let mut prev = 0;
            for &(ix, acc, code) in ms.iter() {
                uleb(&mut out, ix - prev);
                uleb(&mut out, acc);
                uleb(&mut out, code);
                prev = ix;
            }
        }
    }
    section(&mut map, 0x2000, order.len(), class_data_start);

    // The map, last.
    align4(&mut out);
    let map_off = out.len();
    map.push((0x1000, 1, map_off as u32));
    map.sort_by_key(|m| m.2);
    put_u32(&mut out, map.len() as u32);
    for (kind, n, at) in &map {
        put_u16(&mut out, *kind);
        put_u16(&mut out, 0);
        put_u32(&mut out, *n);
        put_u32(&mut out, *at);
    }

    // The tables of ids.
    for (i, ty) in t.types.iter().enumerate() {
        set_u32(&mut out, type_ids + 4 * i, t.string(ty));
    }
    for (i, p) in t.protos.iter().enumerate() {
        let at = proto_ids + 12 * i;
        set_u32(&mut out, at, t.string(&p.shorty()));
        set_u32(&mut out, at + 4, t.ty(&p.ret));
        set_u32(&mut out, at + 8, list_off(t.type_list(&p.params)));
    }
    for (i, f) in t.fields.iter().enumerate() {
        let at = field_ids + 8 * i;
        out[at..at + 2].copy_from_slice(&(t.ty(&f.class) as u16).to_le_bytes());
        out[at + 2..at + 4].copy_from_slice(&(t.ty(&f.ty) as u16).to_le_bytes());
        set_u32(&mut out, at + 4, t.string(&f.name));
    }
    for (i, m) in t.methods.iter().enumerate() {
        let at = method_ids + 8 * i;
        out[at..at + 2].copy_from_slice(&(t.ty(&m.class) as u16).to_le_bytes());
        out[at + 2..at + 4].copy_from_slice(&(t.proto_ix[&m.proto] as u16).to_le_bytes());
        set_u32(&mut out, at + 4, t.string(&m.name));
    }
    if t.protos.len() > 1 << 16 || t.fields.len() > 1 << 16 || t.methods.len() > 1 << 16 {
        return Err(Error::IndexTooLarge);
    }
    const NO_INDEX: u32 = u32::MAX;
    for (i, c) in order.iter().enumerate() {
        let at = class_defs + 32 * i;
        set_u32(&mut out, at, t.ty(&c.name));
        set_u32(&mut out, at + 4, c.access);
        set_u32(
            &mut out,
            at + 8,
            c.superclass.as_deref().map_or(NO_INDEX, |s| t.ty(s)),
        );
        set_u32(&mut out, at + 12, list_off(t.type_list(&c.interfaces)));
        set_u32(&mut out, at + 16, NO_INDEX); // source file
        set_u32(&mut out, at + 20, 0); // annotations
        set_u32(&mut out, at + 24, class_data_offs[i]);
        set_u32(&mut out, at + 28, 0); // static values
    }

    // The header.
    out[..8].copy_from_slice(&version.magic());
    let size = out.len();
    set_u32(&mut out, 32, size as u32);
    set_u32(&mut out, 36, HEADER as u32);
    set_u32(&mut out, 40, 0x1234_5678);
    set_u32(&mut out, 52, map_off as u32);
    let ids = [
        (t.strings.len(), string_ids),
        (t.types.len(), type_ids),
        (t.protos.len(), proto_ids),
        (t.fields.len(), field_ids),
        (t.methods.len(), method_ids),
        (order.len(), class_defs),
    ];
    for (i, (n, at)) in ids.into_iter().enumerate() {
        set_u32(&mut out, 56 + 8 * i, n as u32);
        set_u32(&mut out, 60 + 8 * i, if n == 0 { 0 } else { at as u32 });
    }
    set_u32(&mut out, 104, (size - data) as u32);
    set_u32(&mut out, 108, data as u32);
    let signature = sha1(&out[32..]);
    out[12..32].copy_from_slice(&signature);
    let checksum = adler32(&out[12..]);
    set_u32(&mut out, 8, checksum);
    Ok(out)
}

#[cfg(test)]
mod tests;
