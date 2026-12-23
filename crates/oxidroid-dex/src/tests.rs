//! The format's laws, checked on files this writes by a reader of its own here.

use super::*;
use alloc::string::ToString;

const OBJECT: &str = "Ljava/lang/Object;";
const STRING: &str = "Ljava/lang/String;";

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn read_uleb(b: &[u8], at: &mut usize) -> u32 {
    let (mut v, mut shift) = (0u32, 0);
    loop {
        let x = b[*at];
        *at += 1;
        v |= u32::from(x & 0x7f) << shift;
        if x & 0x80 == 0 {
            return v;
        }
        shift += 7;
    }
}

/// Modified UTF-8 back to a string (what this writes, no more).
fn read_string(b: &[u8], at: usize) -> String {
    let mut at = at;
    let n = read_uleb(b, &mut at) as usize;
    let mut units = Vec::new();
    while b[at] != 0 {
        let x = u16::from(b[at]);
        if x < 0x80 {
            units.push(x);
            at += 1;
        } else if x & 0xe0 == 0xc0 {
            units.push((x & 0x1f) << 6 | u16::from(b[at + 1] & 0x3f));
            at += 2;
        } else {
            units.push(
                (x & 0x0f) << 12 | u16::from(b[at + 1] & 0x3f) << 6 | u16::from(b[at + 2] & 0x3f),
            );
            at += 3;
        }
    }
    assert_eq!(units.len(), n, "the length is in UTF-16 code units");
    String::from_utf16(&units).unwrap()
}

/// A section's (count, offset) from the header: 0 strings, 1 types, ... 5 class defs.
fn ids(b: &[u8], which: usize) -> (usize, usize) {
    (
        u32_at(b, 56 + 8 * which) as usize,
        u32_at(b, 60 + 8 * which) as usize,
    )
}

fn strings(b: &[u8]) -> Vec<String> {
    let (n, off) = ids(b, 0);
    (0..n)
        .map(|i| read_string(b, u32_at(b, off + 4 * i) as usize))
        .collect()
}

fn types(b: &[u8]) -> Vec<String> {
    let s = strings(b);
    let (n, off) = ids(b, 1);
    (0..n)
        .map(|i| s[u32_at(b, off + 4 * i) as usize].clone())
        .collect()
}

/// A class with a constructor, a static method with a loop, a try and a catch, a native
/// method and two fields, in an order of their own.
fn sample(reversed: bool) -> Vec<Class> {
    let mut hello = Class::new("Lt/Hello;", access::PUBLIC, OBJECT);
    hello.interfaces.push("Ljava/lang/Runnable;".into());
    hello.fields = vec![
        Field {
            name: "count".into(),
            ty: "I".into(),
            access: access::STATIC,
        },
        Field {
            name: "name".into(),
            ty: STRING.into(),
            access: access::PRIVATE,
        },
    ];
    let init = Method {
        name: "<init>".into(),
        proto: Proto::new("V", &[]),
        access: access::PUBLIC | access::CONSTRUCTOR,
        code: Some(Code {
            registers: 1,
            insns: vec![
                Insn::Invoke {
                    kind: Invoke::Direct,
                    method: MethodRef::new(OBJECT, "<init>", "V", &[]),
                    args: vec![0],
                },
                Insn::ReturnVoid,
            ],
            tries: vec![],
        }),
    };
    let sum = Method {
        name: "sum".into(),
        proto: Proto::new("I", &["I"]),
        access: access::PUBLIC | access::STATIC,
        code: Some(Code {
            registers: 3,
            insns: vec![
                Insn::Const { dst: 0, value: 0 },
                Insn::Const { dst: 1, value: 0 },
                Insn::Label(Label(1)),
                Insn::If {
                    cmp: Cmp::Ge,
                    a: 1,
                    b: 2,
                    target: Label(2),
                },
                Insn::Binary {
                    op: BinOp::Add,
                    wide: false,
                    dst: 0,
                    a: 0,
                    b: 1,
                },
                Insn::BinaryLit {
                    op: LitOp::Add,
                    dst: 1,
                    src: 1,
                    lit: 1,
                },
                Insn::Goto(Label(1)),
                Insn::Label(Label(2)),
                Insn::Return {
                    value: Value::Single,
                    src: 0,
                },
            ],
            tries: vec![],
        }),
    };
    let run = Method {
        name: "run".into(),
        proto: Proto::new("V", &[]),
        access: access::PUBLIC,
        code: Some(Code {
            registers: 3,
            insns: vec![
                Insn::Label(Label(1)),
                Insn::ConstString {
                    dst: 0,
                    value: "thrown".into(),
                },
                Insn::NewInstance {
                    dst: 1,
                    ty: "Ljava/lang/IllegalStateException;".into(),
                },
                Insn::Invoke {
                    kind: Invoke::Direct,
                    method: MethodRef::new(
                        "Ljava/lang/IllegalStateException;",
                        "<init>",
                        "V",
                        &[STRING],
                    ),
                    args: vec![1, 0],
                },
                Insn::Throw(1),
                Insn::Label(Label(2)),
                Insn::Label(Label(3)),
                Insn::MoveException(0),
                Insn::ReturnVoid,
            ],
            tries: vec![Try {
                start: Label(1),
                end: Label(2),
                catches: vec![("Ljava/lang/IllegalStateException;".into(), Label(3))],
                catch_all: None,
            }],
        }),
    };
    let native = Method {
        name: "fromRust".into(),
        proto: Proto::new("J", &["J", "I"]),
        access: access::PUBLIC | access::STATIC | access::NATIVE,
        code: None,
    };
    hello.methods = vec![init, sum, run, native];
    let mut helper = Class::new("Lt/Helper;", 0, "Lt/Hello;");
    helper.methods.push(Method {
        name: "<init>".into(),
        proto: Proto::new("V", &[]),
        access: access::CONSTRUCTOR,
        code: Some(Code {
            registers: 1,
            insns: vec![
                Insn::Invoke {
                    kind: Invoke::Direct,
                    method: MethodRef::new("Lt/Hello;", "<init>", "V", &[]),
                    args: vec![0],
                },
                Insn::ReturnVoid,
            ],
            tries: vec![],
        }),
    });
    if reversed {
        hello.methods.reverse();
        hello.fields.reverse();
        vec![helper, hello]
    } else {
        vec![hello, helper]
    }
}

#[test]
fn the_header_holds_its_checksum_signature_and_sizes() {
    let b = write(&sample(false)).unwrap();
    assert_eq!(&b[..8], b"dex\n035\0");
    assert_eq!(u32_at(&b, 8), adler32(&b[12..]), "checksum");
    assert_eq!(&b[12..32], &sha1(&b[32..]), "signature");
    assert_eq!(u32_at(&b, 32) as usize, b.len(), "file_size");
    assert_eq!(u32_at(&b, 36), 0x70, "header_size");
    assert_eq!(u32_at(&b, 40), 0x1234_5678, "endian_tag");
    assert_eq!((u32_at(&b, 44), u32_at(&b, 48)), (0, 0), "no link section");
    let (data_size, data_off) = (u32_at(&b, 104) as usize, u32_at(&b, 108) as usize);
    assert_eq!(data_off + data_size, b.len(), "the data runs to the end");
    assert_eq!(data_size % 4, 0);
    assert_eq!(ids(&b, 5).0, 2, "two classes");
}

#[test]
fn tables_are_sorted_and_unique() {
    let b = write(&sample(false)).unwrap();
    let s = strings(&b);
    assert!(
        s.windows(2)
            .all(|w| utf16_order(&w[0], &w[1]) == Ordering::Less),
        "{s:?}"
    );
    let t = types(&b);
    assert!(
        t.windows(2)
            .all(|w| utf16_order(&w[0], &w[1]) == Ordering::Less)
    );
    for want in [
        "Lt/Hello;",
        "Lt/Helper;",
        "I",
        "J",
        "V",
        "Ljava/lang/Runnable;",
    ] {
        assert!(t.iter().any(|x| x == want), "{want} in {t:?}");
    }
    // Protos by (return type, parameters); fields and methods by (class, name, type/proto).
    let (n, off) = ids(&b, 2);
    let protos: Vec<(u32, Vec<u16>)> = (0..n)
        .map(|i| {
            let at = off + 12 * i;
            let list = u32_at(&b, at + 8) as usize;
            let params = if list == 0 {
                Vec::new()
            } else {
                (0..u32_at(&b, list) as usize)
                    .map(|j| u16_at(&b, list + 4 + 2 * j))
                    .collect()
            };
            assert_eq!(
                s[u32_at(&b, at) as usize],
                Proto {
                    ret: t[u32_at(&b, at + 4) as usize].clone(),
                    params: params.iter().map(|&p| t[usize::from(p)].clone()).collect()
                }
                .shorty()
            );
            (u32_at(&b, at + 4), params)
        })
        .collect();
    assert!(protos.windows(2).all(|w| w[0] < w[1]), "{protos:?}");
    for (which, size) in [(3, 8), (4, 8)] {
        let (n, off) = ids(&b, which);
        let keys: Vec<(u16, u32, u16)> = (0..n)
            .map(|i| {
                let at = off + size * i;
                (u16_at(&b, at), u32_at(&b, at + 4), u16_at(&b, at + 2))
            })
            .collect();
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{which}: {keys:?}");
    }
}

#[test]
fn the_map_lists_every_section_in_order() {
    let b = write(&sample(false)).unwrap();
    let map = u32_at(&b, 52) as usize;
    assert_eq!(map % 4, 0);
    let n = u32_at(&b, map) as usize;
    let items: Vec<(u16, u32, u32)> = (0..n)
        .map(|i| {
            let at = map + 4 + 12 * i;
            (u16_at(&b, at), u32_at(&b, at + 4), u32_at(&b, at + 8))
        })
        .collect();
    assert_eq!(items[0], (0x0000, 1, 0), "the header first");
    assert!(items.windows(2).all(|w| w[0].2 < w[1].2), "{items:?}");
    for (which, kind) in [0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006]
        .iter()
        .enumerate()
    {
        let (count, off) = ids(&b, which);
        assert!(
            items.contains(&(*kind, count as u32, off as u32)),
            "{kind:#x} in {items:?}"
        );
    }
    let kinds: Vec<u16> = items.iter().map(|i| i.0).collect();
    for kind in [0x1000, 0x1001, 0x2000, 0x2001, 0x2002] {
        assert!(kinds.contains(&kind), "{kind:#x} in {kinds:?}");
    }
    assert!(items.contains(&(0x2001, 4, items.iter().find(|i| i.0 == 0x2001).unwrap().2)));
    assert!(items.contains(&(0x1000, 1, map as u32)));
}

#[test]
fn the_same_classes_in_another_order_give_the_same_bytes() {
    let a = write(&sample(false)).unwrap();
    assert_eq!(a, write(&sample(false)).unwrap(), "deterministic");
    assert_eq!(
        a,
        write(&sample(true)).unwrap(),
        "order of classes, fields and methods"
    );
}

#[test]
fn a_class_comes_after_what_it_extends() {
    let b = write(&sample(true)).unwrap();
    let t = types(&b);
    let (n, off) = ids(&b, 5);
    let order: Vec<&str> = (0..n)
        .map(|i| t[u32_at(&b, off + 32 * i) as usize].as_str())
        .collect();
    assert_eq!(order, ["Lt/Hello;", "Lt/Helper;"]);
    let mut cycle = sample(false);
    cycle[0].superclass = Some("Lt/Helper;".into());
    assert!(matches!(write(&cycle), Err(Error::BadClasses(_))));
    let twice = [sample(false), sample(false)].concat();
    assert!(matches!(write(&twice), Err(Error::BadClasses(_))));
}

#[test]
fn class_data_sorts_and_splits_members() {
    let b = write(&sample(false)).unwrap();
    let s = strings(&b);
    let (_, defs) = ids(&b, 5);
    let (_, methods) = ids(&b, 4);
    let mut at = u32_at(&b, defs + 24) as usize;
    let counts: Vec<u32> = (0..4).map(|_| read_uleb(&b, &mut at)).collect();
    assert_eq!(counts, [1, 1, 3, 1], "static, instance, direct, virtual");
    for _ in 0..2 {
        read_uleb(&b, &mut at);
        read_uleb(&b, &mut at);
    }
    let mut ix = 0;
    let mut seen = Vec::new();
    for _ in 0..3 {
        ix += read_uleb(&b, &mut at);
        let acc = read_uleb(&b, &mut at);
        let code = read_uleb(&b, &mut at);
        let name = &s[u32_at(&b, methods + 8 * ix as usize + 4) as usize];
        seen.push((name.clone(), acc & access::NATIVE != 0, code == 0));
        if code != 0 {
            assert_eq!(code % 4, 0, "a code item is aligned");
        }
    }
    seen.sort();
    assert_eq!(
        seen,
        [
            ("<init>".to_string(), false, false),
            ("fromRust".to_string(), true, true),
            ("sum".to_string(), false, false),
        ],
        "a native method has no code"
    );
}

/// Encodes one instruction with every index 0x0102 and every label at unit 0.
fn encode(i: &Insn, at: u32) -> Result<Vec<u16>, Error> {
    struct Fixed;
    impl Indices for Fixed {
        fn string(&self, _: &str) -> u32 {
            0x0102
        }
        fn ty(&self, _: &str) -> u32 {
            0x0102
        }
        fn field(&self, _: &FieldRef) -> u32 {
            0x0102
        }
        fn method(&self, _: &MethodRef) -> u32 {
            0x0102
        }
    }
    let mut out = Vec::new();
    i.encode(at, &|_| Ok(0), &Fixed, &mut out)?;
    assert_eq!(out.len() as u32, i.units(), "{i:?}: units");
    Ok(out)
}

#[test]
fn instructions_encode_as_the_bytecode_reference_has_them() {
    let m = MethodRef::new(OBJECT, "toString", STRING, &[]);
    let f = FieldRef::new("Ljava/lang/System;", "out", "Ljava/io/PrintStream;");
    let cases: [(Insn, &[u16]); 16] = [
        (Insn::ReturnVoid, &[0x000e]),
        (Insn::Const { dst: 0, value: 1 }, &[0x1012]),
        (Insn::Const { dst: 3, value: -1 }, &[0xf312]),
        (
            Insn::Const {
                dst: 3,
                value: 1000,
            },
            &[0x0313, 1000],
        ),
        (
            Insn::Const {
                dst: 3,
                value: 0x12_3456,
            },
            &[0x0314, 0x3456, 0x0012],
        ),
        (Insn::Const { dst: 20, value: 1 }, &[0x1413, 1]),
        (
            Insn::ConstString {
                dst: 2,
                value: "x".into(),
            },
            &[0x021a, 0x0102],
        ),
        (
            Insn::Sget {
                kind: Kind::Object,
                dst: 0,
                field: f,
            },
            &[0x0062, 0x0102],
        ),
        (
            Insn::Invoke {
                kind: Invoke::Virtual,
                method: m.clone(),
                args: vec![0, 1],
            },
            &[0x206e, 0x0102, 0x0010],
        ),
        (
            Insn::Invoke {
                kind: Invoke::Static,
                method: m.clone(),
                args: vec![1, 2, 3, 4, 5],
            },
            &[0x5571, 0x0102, 0x4321],
        ),
        (
            Insn::Invoke {
                kind: Invoke::Static,
                method: m,
                args: vec![16, 17],
            },
            &[0x0277, 0x0102, 16],
        ),
        (
            Insn::MoveResult {
                value: Value::Object,
                dst: 7,
            },
            &[0x070c],
        ),
        (
            Insn::Binary {
                op: BinOp::Mul,
                wide: false,
                dst: 1,
                a: 2,
                b: 3,
            },
            &[0x0192, 0x0302],
        ),
        (
            Insn::BinaryLit {
                op: LitOp::Add,
                dst: 1,
                src: 2,
                lit: -2,
            },
            &[0x21d0, 0xfffe],
        ),
        (
            Insn::Move {
                value: Value::Object,
                dst: 1,
                src: 300,
            },
            &[0x0108, 300],
        ),
        (
            Insn::ConstWide {
                dst: 2,
                value: 0x1_0000_0000,
            },
            &[0x0218, 0, 0, 1, 0],
        ),
    ];
    for (i, want) in cases {
        assert_eq!(encode(&i, 0).unwrap(), want, "{i:?}");
    }
    // Branches are relative to the branch: a label at 0 seen from unit 5.
    let back = Insn::IfZero {
        cmp: Cmp::Ne,
        a: 4,
        target: Label(0),
    };
    assert_eq!(encode(&back, 5).unwrap(), [0x0439, (-5i16) as u16]);
    let goto = Insn::Goto(Label(0));
    assert_eq!(encode(&goto, 5).unwrap(), [0x002a, (-5i32) as u16, 0xffff]);
}

#[test]
fn what_a_format_cannot_hold_is_refused() {
    let m = MethodRef::new(OBJECT, "x", "V", &[]);
    let wide = Insn::ArrayLength { dst: 16, array: 0 };
    assert_eq!(encode(&wide, 0), Err(Error::RegisterTooLarge));
    let scattered = Insn::Invoke {
        kind: Invoke::Static,
        method: m,
        args: vec![1, 3, 5, 7, 9, 11],
    };
    assert_eq!(encode(&scattered, 0), Err(Error::Arguments));

    let mut c = sample(false);
    let code = c[0].methods[1].code.as_mut().unwrap();
    code.insns.retain(|i| *i != Insn::Label(Label(2)));
    assert_eq!(write(&c), Err(Error::NoLabel(Label(2))));
    let mut c = sample(false);
    c[0].methods[1].code.as_mut().unwrap().registers = 0;
    assert!(matches!(write(&c), Err(Error::TooFewRegisters(_))));
    let mut c = sample(false);
    c[0].methods[3].code = c[0].methods[1].code.clone();
    assert!(matches!(write(&c), Err(Error::BadMethod(_))));
    let mut c = sample(false);
    c[0].fields[0].ty = "java/lang/String".into();
    assert!(matches!(write(&c), Err(Error::BadDescriptor(_))));
}

#[test]
fn strings_are_modified_utf8_ordered_by_utf16() {
    assert_eq!(string_data("A"), [1, b'A', 0]);
    assert_eq!(string_data("\0"), [1, 0xc0, 0x80, 0]);
    assert_eq!(string_data("é"), [1, 0xc3, 0xa9, 0]);
    assert_eq!(
        string_data("\u{10000}"),
        [2, 0xed, 0xa0, 0x80, 0xed, 0xb0, 0x80, 0],
        "a surrogate pair, each half three bytes"
    );
    // U+10000 is below U+FFFF in UTF-16 (a surrogate, 0xD800), above it in UTF-8.
    assert_eq!(utf16_order("\u{10000}", "\u{ffff}"), Ordering::Less);
    assert_eq!("\u{10000}".cmp("\u{ffff}"), Ordering::Greater);
    assert_eq!(
        read_string(&string_data("a\0é\u{10000}"), 0),
        "a\0é\u{10000}"
    );
}

#[test]
fn tries_and_handlers_follow_the_code() {
    let b = write(&sample(false)).unwrap();
    // The code item of `run`: the one with a try.
    let (_, defs) = ids(&b, 5);
    let mut at = u32_at(&b, defs + 24) as usize;
    let counts: Vec<u32> = (0..4).map(|_| read_uleb(&b, &mut at)).collect();
    for _ in 0..(counts[0] + counts[1]) * 2 + counts[2] * 3 {
        read_uleb(&b, &mut at);
    }
    read_uleb(&b, &mut at);
    read_uleb(&b, &mut at);
    let code = read_uleb(&b, &mut at) as usize;
    assert_eq!(u16_at(&b, code + 6), 1, "one try");
    let units = u32_at(&b, code + 12) as usize;
    let tries = code + 16 + 2 * units + 2 * (units % 2);
    assert_eq!(u32_at(&b, tries), 0, "from the first unit");
    assert_eq!(
        u16_at(&b, tries + 4),
        8,
        "const-string, new-instance, invoke, throw"
    );
    let list = tries + 8;
    assert_eq!(b[list], 1, "one handler list");
    let handler = list + usize::from(u16_at(&b, tries + 6));
    assert_eq!(b[handler], 1, "one typed catch, no catch-all");
    assert_eq!(
        b[handler + 2],
        8,
        "the handler's address, after the type's index"
    );
}

#[test]
fn version_037_differs_from_035_in_its_magic_and_hashes_only() {
    let old = write(&sample(false)).unwrap();
    let new = write_version(&sample(false), Version::V037).unwrap();
    assert_eq!(&new[..8], b"dex\n037\0");
    assert_eq!(old.len(), new.len());
    assert_eq!(old[32..], new[32..], "the same layout after the hashes");
    assert_eq!(new[12..32], sha1(&new[32..]));
    assert_eq!(u32_at(&new, 8), adler32(&new[12..]));
}
