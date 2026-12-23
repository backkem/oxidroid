//! Dalvik bytecode: the instructions this crate can write, their formats, and their encoding
//! ("Dalvik bytecode" and "Dalvik executable instruction formats" in Android's documentation).
//!
//! An instruction names what it refers to (a string, a type, a field, a method) by value; the
//! writer gives each its index once the file's tables are sorted, then encodes. Branches name a
//! [`Label`], placed in the code by [`Insn::Label`]. Where a format depends on a register's or a
//! value's size (`const/4`, `const/16` or `const`; `move`, `move/from16` or `move/16`; an
//! invoke's list or range) the smallest that fits is chosen; a register too large for the only
//! format an instruction has is an error, never a silent truncation.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{Error, FieldRef, MethodRef};

/// A place in a method's code that branches, tries and handlers name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(pub u32);

/// What a move, a move-result or a return carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// 32 bits: an `int`, a `float`, a `boolean`, ...
    Single,
    /// A register pair: a `long` or a `double`.
    Wide,
    /// A reference.
    Object,
}

/// The element or field kind of an array, instance or static access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    /// `int` or `float`.
    Int,
    /// `long` or `double`.
    Wide,
    /// A reference.
    Object,
    /// `boolean`.
    Boolean,
    /// `byte`.
    Byte,
    /// `char`.
    Char,
    /// `short`.
    Short,
}

impl Kind {
    fn offset(self) -> u8 {
        match self {
            Self::Int => 0,
            Self::Wide => 1,
            Self::Object => 2,
            Self::Boolean => 3,
            Self::Byte => 4,
            Self::Char => 5,
            Self::Short => 6,
        }
    }
}

/// How a method is invoked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Invoke {
    /// `invoke-virtual`.
    Virtual,
    /// `invoke-super`.
    Super,
    /// `invoke-direct`: a constructor or a private method.
    Direct,
    /// `invoke-static`.
    Static,
    /// `invoke-interface`.
    Interface,
}

/// A comparison of `if-*` and `if-*z`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cmp {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Less than.
    Lt,
    /// Greater or equal.
    Ge,
    /// Greater than.
    Gt,
    /// Less or equal.
    Le,
}

/// A binary operation on two registers (`add-int`, `mul-long`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BinOp {
    /// `add`.
    Add,
    /// `sub`.
    Sub,
    /// `mul`.
    Mul,
    /// `div`.
    Div,
    /// `rem`.
    Rem,
    /// `and`.
    And,
    /// `or`.
    Or,
    /// `xor`.
    Xor,
    /// `shl`.
    Shl,
    /// `shr`.
    Shr,
    /// `ushr`.
    Ushr,
}

/// An operation of a register and a 16-bit constant (`add-int/lit16`, ...), on `int`s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LitOp {
    /// `add-int/lit16`.
    Add,
    /// `rsub-int`: the constant minus the register.
    RSub,
    /// `mul-int/lit16`.
    Mul,
    /// `div-int/lit16`.
    Div,
    /// `rem-int/lit16`.
    Rem,
    /// `and-int/lit16`.
    And,
    /// `or-int/lit16`.
    Or,
    /// `xor-int/lit16`.
    Xor,
}

/// One instruction, or a label's place.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Insn {
    /// Where a label is; no code.
    Label(Label),
    /// `nop`.
    Nop,
    /// `move`, `move-wide` or `move-object`, in the smallest form that holds the registers.
    Move {
        /// What is moved.
        value: Value,
        /// The register written.
        dst: u16,
        /// The register read.
        src: u16,
    },
    /// `move-result`, `move-result-wide` or `move-result-object`.
    MoveResult {
        /// What the invoke returned.
        value: Value,
        /// The register written.
        dst: u8,
    },
    /// `move-exception`: the first instruction of a handler.
    MoveException(u8),
    /// `return-void`.
    ReturnVoid,
    /// `return`, `return-wide` or `return-object`.
    Return {
        /// What is returned.
        value: Value,
        /// The register returned.
        src: u8,
    },
    /// `const/4`, `const/16` or `const`.
    Const {
        /// The register written.
        dst: u8,
        /// Its value.
        value: i32,
    },
    /// `const-wide/16`, `const-wide/32` or `const-wide`.
    ConstWide {
        /// The first register of the pair written.
        dst: u8,
        /// Its value.
        value: i64,
    },
    /// `const-string`.
    ConstString {
        /// The register written.
        dst: u8,
        /// The string.
        value: String,
    },
    /// `const-class`.
    ConstClass {
        /// The register written.
        dst: u8,
        /// The class's descriptor.
        ty: String,
    },
    /// `check-cast`.
    CheckCast {
        /// The register checked.
        reg: u8,
        /// The type it must be.
        ty: String,
    },
    /// `instance-of`.
    InstanceOf {
        /// The register written (0 or 1).
        dst: u8,
        /// The reference tested.
        src: u8,
        /// The type.
        ty: String,
    },
    /// `array-length`.
    ArrayLength {
        /// The register written.
        dst: u8,
        /// The array.
        array: u8,
    },
    /// `new-instance`.
    NewInstance {
        /// The register written.
        dst: u8,
        /// The class.
        ty: String,
    },
    /// `new-array`.
    NewArray {
        /// The register written.
        dst: u8,
        /// The register that holds the length.
        size: u8,
        /// The array's type (`[B`, ...).
        ty: String,
    },
    /// `throw`.
    Throw(u8),
    /// `goto/32`, which may branch anywhere, itself included.
    Goto(Label),
    /// `if-eq`, `if-lt`, ...: compares two registers.
    If {
        /// The comparison.
        cmp: Cmp,
        /// The left register.
        a: u8,
        /// The right register.
        b: u8,
        /// Where to go when it holds.
        target: Label,
    },
    /// `if-eqz`, `if-ltz`, ...: compares a register with zero.
    IfZero {
        /// The comparison.
        cmp: Cmp,
        /// The register.
        a: u8,
        /// Where to go when it holds.
        target: Label,
    },
    /// `aget`, `aget-object`, ...
    Aget {
        /// The element kind.
        kind: Kind,
        /// The register written.
        dst: u8,
        /// The array.
        array: u8,
        /// The index.
        index: u8,
    },
    /// `aput`, `aput-object`, ...
    Aput {
        /// The element kind.
        kind: Kind,
        /// The register stored.
        src: u8,
        /// The array.
        array: u8,
        /// The index.
        index: u8,
    },
    /// `iget`, `iget-object`, ...
    Iget {
        /// The field's kind.
        kind: Kind,
        /// The register written.
        dst: u8,
        /// The object.
        object: u8,
        /// The field.
        field: FieldRef,
    },
    /// `iput`, `iput-object`, ...
    Iput {
        /// The field's kind.
        kind: Kind,
        /// The register stored.
        src: u8,
        /// The object.
        object: u8,
        /// The field.
        field: FieldRef,
    },
    /// `sget`, `sget-object`, ...
    Sget {
        /// The field's kind.
        kind: Kind,
        /// The register written.
        dst: u8,
        /// The field.
        field: FieldRef,
    },
    /// `sput`, `sput-object`, ...
    Sput {
        /// The field's kind.
        kind: Kind,
        /// The register stored.
        src: u8,
        /// The field.
        field: FieldRef,
    },
    /// `invoke-*`: up to five registers below 16 as a list, otherwise consecutive registers
    /// as a range. A `long` or `double` argument takes two registers, both listed.
    Invoke {
        /// How.
        kind: Invoke,
        /// The method.
        method: MethodRef,
        /// The argument registers, `this` first for all but a static method.
        args: Vec<u16>,
    },
    /// `add-int`, `mul-long`, ...
    Binary {
        /// The operation.
        op: BinOp,
        /// `long` rather than `int`.
        wide: bool,
        /// The register written.
        dst: u8,
        /// The left operand.
        a: u8,
        /// The right operand.
        b: u8,
    },
    /// `add-int/lit16`, ...
    BinaryLit {
        /// The operation.
        op: LitOp,
        /// The register written.
        dst: u8,
        /// The register operand.
        src: u8,
        /// The constant.
        lit: i16,
    },
    /// `int-to-long`.
    IntToLong {
        /// The first register of the pair written.
        dst: u8,
        /// The `int`.
        src: u8,
    },
    /// `long-to-int`.
    LongToInt {
        /// The register written.
        dst: u8,
        /// The first register of the pair read.
        src: u8,
    },
}

/// The indices the file's sorted tables give what instructions refer to.
pub(crate) trait Indices {
    fn string(&self, s: &str) -> u32;
    fn ty(&self, t: &str) -> u32;
    fn field(&self, f: &FieldRef) -> u32;
    fn method(&self, m: &MethodRef) -> u32;
}

/// Everything an instruction refers to, for the tables.
pub(crate) enum Ref<'a> {
    String(&'a str),
    Type(&'a str),
    Field(&'a FieldRef),
    Method(&'a MethodRef),
}

impl Insn {
    pub(crate) fn refs(&self) -> Option<Ref<'_>> {
        Some(match self {
            Self::ConstString { value, .. } => Ref::String(value),
            Self::ConstClass { ty, .. }
            | Self::CheckCast { ty, .. }
            | Self::InstanceOf { ty, .. }
            | Self::NewInstance { ty, .. }
            | Self::NewArray { ty, .. } => Ref::Type(ty),
            Self::Iget { field, .. }
            | Self::Iput { field, .. }
            | Self::Sget { field, .. }
            | Self::Sput { field, .. } => Ref::Field(field),
            Self::Invoke { method, .. } => Ref::Method(method),
            _ => return None,
        })
    }

    /// The instruction's size in 16-bit code units; it depends on registers and constants, never
    /// on indices, so labels can be placed before the tables are sorted.
    pub(crate) fn units(&self) -> u32 {
        match self {
            Self::Label(_) => 0,
            Self::Nop
            | Self::MoveResult { .. }
            | Self::MoveException(_)
            | Self::ReturnVoid
            | Self::Return { .. }
            | Self::ArrayLength { .. }
            | Self::Throw(_)
            | Self::IntToLong { .. }
            | Self::LongToInt { .. } => 1,
            Self::Move { dst, src, .. } => {
                if *dst < 16 && *src < 16 {
                    1
                } else if *dst < 256 {
                    2
                } else {
                    3
                }
            }
            Self::Const { dst, value } => {
                if *dst < 16 && (-8..8).contains(value) {
                    1
                } else if i16::try_from(*value).is_ok() {
                    2
                } else {
                    3
                }
            }
            Self::ConstWide { value, .. } => {
                if i16::try_from(*value).is_ok() {
                    2
                } else if i32::try_from(*value).is_ok() {
                    3
                } else {
                    5
                }
            }
            Self::Goto(_) | Self::Invoke { .. } => 3,
            _ => 2,
        }
    }

    /// The registers an invoke passes, for the method's `outs_size`.
    pub(crate) fn outs(&self) -> usize {
        match self {
            Self::Invoke { args, .. } => args.len(),
            _ => 0,
        }
    }

    /// Appends the instruction at code unit `at`.
    pub(crate) fn encode(
        &self,
        at: u32,
        labels: &dyn Fn(Label) -> Result<u32, Error>,
        ix: &dyn Indices,
        out: &mut Vec<u16>,
    ) -> Result<(), Error> {
        let op = |op: u8, aa: u8| u16::from(op) | u16::from(aa) << 8;
        let op_ba = |op: u8, a: u8, b: u8| -> Result<u16, Error> {
            Ok(u16::from(op) | u16::from(nibble(a)?) << 8 | u16::from(nibble(b)?) << 12)
        };
        let index16 = |i: u32| u16::try_from(i).map_err(|_| Error::IndexTooLarge);
        let branch =
            |target: Label| -> Result<i32, Error> { Ok(labels(target)? as i32 - at as i32) };
        let branch16 = |target: Label| -> Result<u16, Error> {
            i16::try_from(branch(target)?)
                .map(|o| o as u16)
                .map_err(|_| Error::BranchTooFar)
        };
        match self {
            Self::Label(_) => {}
            Self::Nop => out.push(0),
            Self::Move { value, dst, src } => {
                let base = match value {
                    Value::Single => 0x01,
                    Value::Wide => 0x04,
                    Value::Object => 0x07,
                };
                if *dst < 16 && *src < 16 {
                    out.push(op_ba(base, *dst as u8, *src as u8)?);
                } else if *dst < 256 {
                    out.extend([op(base + 1, *dst as u8), *src]);
                } else {
                    out.extend([op(base + 2, 0), *dst, *src]);
                }
            }
            Self::MoveResult { value, dst } => {
                let code = match value {
                    Value::Single => 0x0a,
                    Value::Wide => 0x0b,
                    Value::Object => 0x0c,
                };
                out.push(op(code, *dst));
            }
            Self::MoveException(r) => out.push(op(0x0d, *r)),
            Self::ReturnVoid => out.push(op(0x0e, 0)),
            Self::Return { value, src } => {
                let code = match value {
                    Value::Single => 0x0f,
                    Value::Wide => 0x10,
                    Value::Object => 0x11,
                };
                out.push(op(code, *src));
            }
            Self::Const { dst, value } => {
                if *dst < 16 && (-8..8).contains(value) {
                    out.push(0x12 | u16::from(*dst) << 8 | ((*value as u16) & 0xf) << 12);
                } else if let Ok(v) = i16::try_from(*value) {
                    out.extend([op(0x13, *dst), v as u16]);
                } else {
                    let v = *value as u32;
                    out.extend([op(0x14, *dst), v as u16, (v >> 16) as u16]);
                }
            }
            Self::ConstWide { dst, value } => {
                if let Ok(v) = i16::try_from(*value) {
                    out.extend([op(0x16, *dst), v as u16]);
                } else if let Ok(v) = i32::try_from(*value) {
                    let v = v as u32;
                    out.extend([op(0x17, *dst), v as u16, (v >> 16) as u16]);
                } else {
                    let v = *value as u64;
                    out.push(op(0x18, *dst));
                    out.extend((0..4).map(|i| (v >> (16 * i)) as u16));
                }
            }
            Self::ConstString { dst, value } => {
                out.extend([op(0x1a, *dst), index16(ix.string(value))?]);
            }
            Self::ConstClass { dst, ty } => out.extend([op(0x1c, *dst), index16(ix.ty(ty))?]),
            Self::CheckCast { reg, ty } => out.extend([op(0x1f, *reg), index16(ix.ty(ty))?]),
            Self::InstanceOf { dst, src, ty } => {
                out.extend([op_ba(0x20, *dst, *src)?, index16(ix.ty(ty))?]);
            }
            Self::ArrayLength { dst, array } => out.push(op_ba(0x21, *dst, *array)?),
            Self::NewInstance { dst, ty } => out.extend([op(0x22, *dst), index16(ix.ty(ty))?]),
            Self::NewArray { dst, size, ty } => {
                out.extend([op_ba(0x23, *dst, *size)?, index16(ix.ty(ty))?]);
            }
            Self::Throw(r) => out.push(op(0x27, *r)),
            Self::Goto(target) => {
                let o = branch(*target)? as u32;
                out.extend([op(0x2a, 0), o as u16, (o >> 16) as u16]);
            }
            Self::If { cmp, a, b, target } => {
                out.extend([op_ba(0x32 + cmp_code(*cmp), *a, *b)?, branch16(*target)?]);
            }
            Self::IfZero { cmp, a, target } => {
                out.extend([op(0x38 + cmp_code(*cmp), *a), branch16(*target)?]);
            }
            Self::Aget {
                kind,
                dst,
                array,
                index,
            } => out.extend([
                op(0x44 + kind.offset(), *dst),
                u16::from(*array) | u16::from(*index) << 8,
            ]),
            Self::Aput {
                kind,
                src,
                array,
                index,
            } => out.extend([
                op(0x4b + kind.offset(), *src),
                u16::from(*array) | u16::from(*index) << 8,
            ]),
            Self::Iget {
                kind,
                dst,
                object,
                field,
            } => out.extend([
                op_ba(0x52 + kind.offset(), *dst, *object)?,
                index16(ix.field(field))?,
            ]),
            Self::Iput {
                kind,
                src,
                object,
                field,
            } => out.extend([
                op_ba(0x59 + kind.offset(), *src, *object)?,
                index16(ix.field(field))?,
            ]),
            Self::Sget { kind, dst, field } => {
                out.extend([op(0x60 + kind.offset(), *dst), index16(ix.field(field))?]);
            }
            Self::Sput { kind, src, field } => {
                out.extend([op(0x67 + kind.offset(), *src), index16(ix.field(field))?]);
            }
            Self::Invoke { kind, method, args } => {
                let base = match kind {
                    Invoke::Virtual => 0x6e,
                    Invoke::Super => 0x6f,
                    Invoke::Direct => 0x70,
                    Invoke::Static => 0x71,
                    Invoke::Interface => 0x72,
                };
                let m = index16(ix.method(method))?;
                if args.len() <= 5 && args.iter().all(|&r| r < 16) {
                    let r = |i: usize| args.get(i).copied().unwrap_or(0);
                    out.extend([
                        u16::from(base) | r(4) << 8 | (args.len() as u16) << 12,
                        m,
                        r(0) | r(1) << 4 | r(2) << 8 | r(3) << 12,
                    ]);
                } else {
                    let first = args[0];
                    let consecutive = args
                        .iter()
                        .enumerate()
                        .all(|(i, &r)| usize::from(r) == usize::from(first) + i);
                    let count = u8::try_from(args.len()).map_err(|_| Error::Arguments)?;
                    if !consecutive {
                        return Err(Error::Arguments);
                    }
                    out.extend([op(base + 6, count), m, first]);
                }
            }
            Self::Binary {
                op: o,
                wide,
                dst,
                a,
                b,
            } => {
                let base = if *wide { 0x9b } else { 0x90 };
                out.extend([
                    op(base + *o as u8, *dst),
                    u16::from(*a) | u16::from(*b) << 8,
                ]);
            }
            Self::BinaryLit {
                op: o,
                dst,
                src,
                lit,
            } => {
                out.extend([op_ba(0xd0 + *o as u8, *dst, *src)?, *lit as u16]);
            }
            Self::IntToLong { dst, src } => out.push(op_ba(0x81, *dst, *src)?),
            Self::LongToInt { dst, src } => out.push(op_ba(0x84, *dst, *src)?),
        }
        Ok(())
    }
}

fn nibble(r: u8) -> Result<u8, Error> {
    if r < 16 {
        Ok(r)
    } else {
        Err(Error::RegisterTooLarge)
    }
}

fn cmp_code(c: Cmp) -> u8 {
    match c {
        Cmp::Eq => 0,
        Cmp::Ne => 1,
        Cmp::Lt => 2,
        Cmp::Ge => 3,
        Cmp::Gt => 4,
        Cmp::Le => 5,
    }
}
