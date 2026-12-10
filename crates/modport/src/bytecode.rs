//! JVM instructions, decoded from a method's code into a form the translator works with.

use crate::classfile::{ClassFile, Constant, MemberRef, ParseError};

/// The kind of a value on the operand stack or in a local: the JVM's computational types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum K {
    I,
    J,
    F,
    D,
    A,
}

impl K {
    pub fn wide(self) -> bool {
        matches!(self, K::J | K::D)
    }

    pub fn of_descriptor(descriptor: &str) -> Option<K> {
        match descriptor.as_bytes().first()? {
            b'V' => None,
            b'J' => Some(K::J),
            b'F' => Some(K::F),
            b'D' => Some(K::D),
            b'L' | b'[' => Some(K::A),
            _ => Some(K::I),
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            K::I => "i",
            K::J => "j",
            K::F => "f",
            K::D => "d",
            K::A => "a",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Shl,
    Shr,
    Ushr,
    And,
    Or,
    Xor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cond {
    Eq,
    Ne,
    Lt,
    Ge,
    Gt,
    Le,
}

impl Cond {
    pub fn rust(self) -> &'static str {
        match self {
            Cond::Eq => "==",
            Cond::Ne => "!=",
            Cond::Lt => "<",
            Cond::Ge => ">=",
            Cond::Gt => ">",
            Cond::Le => "<=",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invoke {
    Virtual,
    Special,
    Static,
    Interface,
}

#[derive(Clone, Debug)]
pub enum Op {
    Nop,
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Null,
    Ldc(Constant),
    Load(K, u16),
    Store(K, u16),
    Iinc(u16, i32),
    /// Array element kind: one of `IJFDABCSZ`, where `Z` and `B` share `baload`.
    ArrayLoad(u8),
    ArrayStore(u8),
    Pop,
    Pop2,
    Dup,
    DupX1,
    DupX2,
    Dup2,
    Dup2X1,
    Dup2X2,
    Swap,
    Arith(K, Arith),
    Neg(K),
    Convert(K, K),
    /// `i2b`, `i2c` or `i2s`.
    Narrow(u8),
    Lcmp,
    Fcmp(i32),
    Dcmp(i32),
    If(Cond, u32),
    IfCmp(Cond, u32),
    IfRef(bool, u32),
    IfNull(bool, u32),
    Goto(u32),
    Jsr(u32),
    Ret(u16),
    TableSwitch { default: u32, low: i32, targets: Vec<u32> },
    LookupSwitch { default: u32, pairs: Vec<(i32, u32)> },
    Return(Option<K>),
    GetStatic(MemberRef),
    PutStatic(MemberRef),
    GetField(MemberRef),
    PutField(MemberRef),
    Invoke(Invoke, MemberRef),
    InvokeDynamic { bootstrap: usize, name: String, descriptor: String },
    New(String),
    NewArray(u8),
    ANewArray(String),
    MultiANewArray(String, u8),
    ArrayLength,
    AThrow,
    CheckCast(String),
    InstanceOf(String),
    MonitorEnter,
    MonitorExit,
}

#[derive(Clone, Debug)]
pub struct Insn {
    pub pc: u32,
    pub op: Op,
}

impl Op {
    /// Where control can go besides the next instruction.
    pub fn targets(&self) -> Vec<u32> {
        match self {
            Op::If(_, target) | Op::IfCmp(_, target) | Op::IfRef(_, target) | Op::IfNull(_, target) | Op::Goto(target) | Op::Jsr(target) => vec![*target],
            Op::TableSwitch { default, targets, .. } => std::iter::once(*default).chain(targets.iter().copied()).collect(),
            Op::LookupSwitch { default, pairs } => std::iter::once(*default).chain(pairs.iter().map(|(_, target)| *target)).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether control never falls through to the next instruction.
    pub fn ends_flow(&self) -> bool {
        matches!(self, Op::Goto(_) | Op::Return(_) | Op::AThrow | Op::TableSwitch { .. } | Op::LookupSwitch { .. } | Op::Ret(_) | Op::Jsr(_))
    }
}

fn kind_of(index: u8) -> K {
    match index {
        0 => K::I,
        1 => K::J,
        2 => K::F,
        3 => K::D,
        _ => K::A,
    }
}

const ARRAY_KINDS: [u8; 8] = [b'I', b'J', b'F', b'D', b'A', b'B', b'C', b'S'];

pub fn decode(code: &[u8], class: &ClassFile) -> Result<Vec<Insn>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0usize;
    let short = |at: usize| -> Result<i16, ParseError> { code.get(at..at + 2).map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]])).ok_or_else(|| ParseError("code ends early".to_owned())) };
    let int = |at: usize| -> Result<i32, ParseError> { code.get(at..at + 4).map(|bytes| i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])).ok_or_else(|| ParseError("code ends early".to_owned())) };
    let byte = |at: usize| -> Result<u8, ParseError> { code.get(at).copied().ok_or_else(|| ParseError("code ends early".to_owned())) };
    while at < code.len() {
        let pc = at as u32;
        let opcode = code[at];
        let relative = |offset: i32| (pc as i64 + i64::from(offset)) as u32;
        let (op, length) = match opcode {
            0x00 => (Op::Nop, 1),
            0x01 => (Op::Null, 1),
            0x02..=0x08 => (Op::Int(i32::from(opcode) - 3), 1),
            0x09 | 0x0a => (Op::Long(i64::from(opcode - 0x09)), 1),
            0x0b..=0x0d => (Op::Float(f32::from(opcode - 0x0b)), 1),
            0x0e | 0x0f => (Op::Double(f64::from(opcode - 0x0e)), 1),
            0x10 => (Op::Int(i32::from(byte(at + 1)? as i8)), 2),
            0x11 => (Op::Int(i32::from(short(at + 1)?)), 3),
            0x12 => (Op::Ldc(class.constant(u16::from(byte(at + 1)?))?), 2),
            0x13 | 0x14 => (Op::Ldc(class.constant(short(at + 1)? as u16)?), 3),
            0x15..=0x19 => (Op::Load(kind_of(opcode - 0x15), u16::from(byte(at + 1)?)), 2),
            0x1a..=0x2d => {
                let index = opcode - 0x1a;
                (Op::Load(kind_of(index / 4), u16::from(index % 4)), 1)
            }
            0x2e..=0x35 => (Op::ArrayLoad(ARRAY_KINDS[usize::from(opcode - 0x2e)]), 1),
            0x36..=0x3a => (Op::Store(kind_of(opcode - 0x36), u16::from(byte(at + 1)?)), 2),
            0x3b..=0x4e => {
                let index = opcode - 0x3b;
                (Op::Store(kind_of(index / 4), u16::from(index % 4)), 1)
            }
            0x4f..=0x56 => (Op::ArrayStore(ARRAY_KINDS[usize::from(opcode - 0x4f)]), 1),
            0x57 => (Op::Pop, 1),
            0x58 => (Op::Pop2, 1),
            0x59 => (Op::Dup, 1),
            0x5a => (Op::DupX1, 1),
            0x5b => (Op::DupX2, 1),
            0x5c => (Op::Dup2, 1),
            0x5d => (Op::Dup2X1, 1),
            0x5e => (Op::Dup2X2, 1),
            0x5f => (Op::Swap, 1),
            0x60..=0x73 => {
                let index = opcode - 0x60;
                let arith = [Arith::Add, Arith::Sub, Arith::Mul, Arith::Div, Arith::Rem][usize::from(index / 4)];
                (Op::Arith(kind_of(index % 4), arith), 1)
            }
            0x74..=0x77 => (Op::Neg(kind_of(opcode - 0x74)), 1),
            0x78..=0x7d => {
                let index = opcode - 0x78;
                let arith = [Arith::Shl, Arith::Shr, Arith::Ushr][usize::from(index / 2)];
                (Op::Arith(if index % 2 == 0 { K::I } else { K::J }, arith), 1)
            }
            0x7e..=0x83 => {
                let index = opcode - 0x7e;
                let arith = [Arith::And, Arith::Or, Arith::Xor][usize::from(index / 2)];
                (Op::Arith(if index % 2 == 0 { K::I } else { K::J }, arith), 1)
            }
            0x84 => (Op::Iinc(u16::from(byte(at + 1)?), i32::from(byte(at + 2)? as i8)), 3),
            0x85 => (Op::Convert(K::I, K::J), 1),
            0x86 => (Op::Convert(K::I, K::F), 1),
            0x87 => (Op::Convert(K::I, K::D), 1),
            0x88 => (Op::Convert(K::J, K::I), 1),
            0x89 => (Op::Convert(K::J, K::F), 1),
            0x8a => (Op::Convert(K::J, K::D), 1),
            0x8b => (Op::Convert(K::F, K::I), 1),
            0x8c => (Op::Convert(K::F, K::J), 1),
            0x8d => (Op::Convert(K::F, K::D), 1),
            0x8e => (Op::Convert(K::D, K::I), 1),
            0x8f => (Op::Convert(K::D, K::J), 1),
            0x90 => (Op::Convert(K::D, K::F), 1),
            0x91 => (Op::Narrow(b'B'), 1),
            0x92 => (Op::Narrow(b'C'), 1),
            0x93 => (Op::Narrow(b'S'), 1),
            0x94 => (Op::Lcmp, 1),
            0x95 => (Op::Fcmp(-1), 1),
            0x96 => (Op::Fcmp(1), 1),
            0x97 => (Op::Dcmp(-1), 1),
            0x98 => (Op::Dcmp(1), 1),
            0x99..=0x9e => (Op::If([Cond::Eq, Cond::Ne, Cond::Lt, Cond::Ge, Cond::Gt, Cond::Le][usize::from(opcode - 0x99)], relative(i32::from(short(at + 1)?))), 3),
            0x9f..=0xa4 => (Op::IfCmp([Cond::Eq, Cond::Ne, Cond::Lt, Cond::Ge, Cond::Gt, Cond::Le][usize::from(opcode - 0x9f)], relative(i32::from(short(at + 1)?))), 3),
            0xa5 => (Op::IfRef(true, relative(i32::from(short(at + 1)?))), 3),
            0xa6 => (Op::IfRef(false, relative(i32::from(short(at + 1)?))), 3),
            0xa7 => (Op::Goto(relative(i32::from(short(at + 1)?))), 3),
            0xa8 => (Op::Jsr(relative(i32::from(short(at + 1)?))), 3),
            0xa9 => (Op::Ret(u16::from(byte(at + 1)?)), 2),
            0xaa => {
                let base = (at + 4) & !3;
                let default = relative(int(base)?);
                let low = int(base + 4)?;
                let high = int(base + 8)?;
                let count = usize::try_from(i64::from(high) - i64::from(low) + 1).map_err(|_| ParseError("bad tableswitch".to_owned()))?;
                let mut targets = Vec::with_capacity(count);
                for index in 0..count {
                    targets.push(relative(int(base + 12 + index * 4)?));
                }
                (Op::TableSwitch { default, low, targets }, base + 12 + count * 4 - at)
            }
            0xab => {
                let base = (at + 4) & !3;
                let default = relative(int(base)?);
                let count = usize::try_from(int(base + 4)?).map_err(|_| ParseError("bad lookupswitch".to_owned()))?;
                let mut pairs = Vec::with_capacity(count);
                for index in 0..count {
                    pairs.push((int(base + 8 + index * 8)?, relative(int(base + 12 + index * 8)?)));
                }
                (Op::LookupSwitch { default, pairs }, base + 8 + count * 8 - at)
            }
            0xac..=0xb0 => (Op::Return(Some(kind_of(opcode - 0xac))), 1),
            0xb1 => (Op::Return(None), 1),
            0xb2 => (Op::GetStatic(class.member(short(at + 1)? as u16)?), 3),
            0xb3 => (Op::PutStatic(class.member(short(at + 1)? as u16)?), 3),
            0xb4 => (Op::GetField(class.member(short(at + 1)? as u16)?), 3),
            0xb5 => (Op::PutField(class.member(short(at + 1)? as u16)?), 3),
            0xb6 => (Op::Invoke(Invoke::Virtual, class.member(short(at + 1)? as u16)?), 3),
            0xb7 => (Op::Invoke(Invoke::Special, class.member(short(at + 1)? as u16)?), 3),
            0xb8 => (Op::Invoke(Invoke::Static, class.member(short(at + 1)? as u16)?), 3),
            0xb9 => (Op::Invoke(Invoke::Interface, class.member(short(at + 1)? as u16)?), 5),
            0xba => {
                let (bootstrap, name, descriptor) = class.invoke_dynamic(short(at + 1)? as u16)?;
                (Op::InvokeDynamic { bootstrap, name, descriptor }, 5)
            }
            0xbb => (Op::New(class.class_name(short(at + 1)? as u16)?), 3),
            0xbc => (Op::NewArray(match byte(at + 1)? {
                4 => b'Z',
                5 => b'C',
                6 => b'F',
                7 => b'D',
                8 => b'B',
                9 => b'S',
                10 => b'I',
                _ => b'J',
            }), 2),
            0xbd => (Op::ANewArray(class.class_name(short(at + 1)? as u16)?), 3),
            0xbe => (Op::ArrayLength, 1),
            0xbf => (Op::AThrow, 1),
            0xc0 => (Op::CheckCast(class.class_name(short(at + 1)? as u16)?), 3),
            0xc1 => (Op::InstanceOf(class.class_name(short(at + 1)? as u16)?), 3),
            0xc2 => (Op::MonitorEnter, 1),
            0xc3 => (Op::MonitorExit, 1),
            0xc4 => {
                let inner = byte(at + 1)?;
                let index = short(at + 2)? as u16;
                match inner {
                    0x15..=0x19 => (Op::Load(kind_of(inner - 0x15), index), 4),
                    0x36..=0x3a => (Op::Store(kind_of(inner - 0x36), index), 4),
                    0x84 => (Op::Iinc(index, i32::from(short(at + 4)?)), 6),
                    0xa9 => (Op::Ret(index), 4),
                    other => return Err(ParseError(format!("bad wide opcode {other:#x}"))),
                }
            }
            0xc5 => (Op::MultiANewArray(class.class_name(short(at + 1)? as u16)?, byte(at + 3)?), 4),
            0xc6 => (Op::IfNull(true, relative(i32::from(short(at + 1)?))), 3),
            0xc7 => (Op::IfNull(false, relative(i32::from(short(at + 1)?))), 3),
            0xc8 => (Op::Goto(relative(int(at + 1)?)), 5),
            0xc9 => (Op::Jsr(relative(int(at + 1)?)), 5),
            other => return Err(ParseError(format!("unknown opcode {other:#x} at {pc}"))),
        };
        out.push(Insn { pc, op });
        at += length;
    }
    Ok(out)
}
