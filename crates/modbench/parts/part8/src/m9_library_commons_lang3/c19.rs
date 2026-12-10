#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 48i32;
if s0i < s1i { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l0i;
s1i = 57i32;
if s0i > s1i { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("org/apache/commons/lang3/CharUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c19::m7, &[Value::I(s0i)]))?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l0i;
s1i = 97i32;
if s0i < s1i { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = l0i;
s1i = 102i32;
if s0i <= s1i { pc = 31; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l0i;
s1i = 65i32;
if s0i < s1i { pc = 35; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = l0i;
s1i = 70i32;
if s0i > s1i { pc = 35; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 1i32;
pc = 36; continue 'run;
}
35 => {
s0i = 0i32;
pc = 36; continue 'run;
}
36 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 48i32;
if s0i < s1i { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l0i;
s1i = 55i32;
if s0i > s1i { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = (s0i as u16) as i32;
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(C)Ljava/lang/String;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 128i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_commons_lang3::c19::m26, descriptor: "(I)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m279, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/String;")?;
rt.put_static("org/apache/commons/lang3/CharUtils", "CHAR_STRING_ARRAY", Value::R(s0a.clone()))?;
s0i = 16i32;
s0a = rt.new_array(b'C', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 48i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 49i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 50i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 51i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 52i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 53i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 54i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 55i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 56i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 57i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 97i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 98i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 99i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 100i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 101i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 102i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("org/apache/commons/lang3/CharUtils", "HEX_DIGITS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/CharUtils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "compare", descriptor: "(CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAscii", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiAlpha", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiAlphaLower", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiAlphanumeric", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiAlphaUpper", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiControl", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiNumeric", descriptor: "(C)Z", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiPrintable", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isHex", descriptor: "(C)Z", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isOctal", descriptor: "(C)Z", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toChar", descriptor: "(Ljava/lang/Character;)C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toChar", descriptor: "(Ljava/lang/Character;C)C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toChar", descriptor: "(Ljava/lang/String;)C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toChar", descriptor: "(Ljava/lang/String;C)C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCharacterObject", descriptor: "(C)Ljava/lang/Character;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toCharacterObject", descriptor: "(Ljava/lang/String;)Ljava/lang/Character;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntValue", descriptor: "(C)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntValue", descriptor: "(CI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntValue", descriptor: "(Ljava/lang/Character;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntValue", descriptor: "(Ljava/lang/Character;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/lang/Character;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unicodeEscaped", descriptor: "(C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unicodeEscaped", descriptor: "(Ljava/lang/Character;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(I)Ljava/lang/String;", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CHAR_STRING_ARRAY", descriptor: "[Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "HEX_DIGITS", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LF", descriptor: "C", is_static: true, constant: Some(Constant::Int(10)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CR", descriptor: "C", is_static: true, constant: Some(Constant::Int(13)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NUL", descriptor: "C", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
