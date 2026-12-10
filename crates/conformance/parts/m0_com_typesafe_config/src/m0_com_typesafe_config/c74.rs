#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 20; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
20 => {
s0a = l0a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 27; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0i < 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l0i;
s1i = 31i32;
if s0i > s1i { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 0i32;
l2i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 213; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
pc = match s0i { 8i32 => 130, 9i32 => 160, 10i32 => 120, 12i32 => 140, 13i32 => 150, 34i32 => 100, 92i32 => 110, _ => 170 }; continue 'run;
}
100 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\\""));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
110 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\\\"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
120 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
130 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\b"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
140 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\f"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
150 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\r"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
160 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\t"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
170 => {
s0i = l3i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m2, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 201; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\u%04x"));
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5i = l3i;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s1a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 207; continue 'run;
}
201 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 207; continue 'run;
}
207 => {
l2i = l2i.wrapping_add(1i32);
pc = 17; continue 'run;
}
213 => {
s0a = l1a.clone();
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "codePointAt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l1i = s0i;
s0i = l1i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(I)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = l1i;
s1i = 45i32;
if s0i != s1i { pc = 36; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s1a = Some(rt.intern("include"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 81; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1a = Some(rt.intern("true"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 81; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s1a = Some(rt.intern("false"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 81; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s1a = Some(rt.intern("null"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 81; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s1a = Some(rt.intern("//"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "contains", "(Ljava/lang/CharSequence;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
86 => {
s0i = 0i32;
l2i = s0i;
pc = 88; continue 'run;
}
88 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 133; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLetter", "(C)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 127; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(C)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 127; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0i = l3i;
s1i = 45i32;
if s0i == s1i { pc = 127; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
127 => {
l2i = l2i.wrapping_add(1i32);
pc = 88; continue 'run;
}
133 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
pc = match s0i { 10i32 => 60, 32i32 => 60, 160i32 => 60, 8199i32 => 60, 8239i32 => 60, 65279i32 => 60, _ => 62 }; continue 'run;
}
60 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
62 => {
s0i = l0i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isWhitespace", "(I)Z", &[Value::I(s0i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0i = 0i32;
l2i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 68; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s1i = 32i32;
if s0i == s1i { pc = 36; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = l3i;
s1i = 10i32;
if s0i != s1i { pc = 42; continue 'run; }
pc = 36; continue 'run;
}
36 => {
l2i = l2i.wrapping_add(1i32);
pc = 65; continue 'run;
}
42 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "codePointAt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0i = l4i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m5, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 68; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = l2i;
s1i = l4i;
s1i = rt.invoke(Call::Static, "java/lang/Character", "charCount", "(I)I", &[Value::I(s1i)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
pc = 65; continue 'run;
}
65 => {
pc = 13; continue 'run;
}
68 => {
s0i = l1i;
l3i = s0i;
pc = 70; continue 'run;
}
70 => {
s0i = l3i;
s1i = l2i;
if s0i <= s1i { pc = 155; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0i = l4i;
s1i = 32i32;
if s0i == s1i { pc = 98; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0i = l4i;
s1i = 10i32;
if s0i != s1i { pc = 104; continue 'run; }
pc = 98; continue 'run;
}
98 => {
l3i = l3i.wrapping_add(-1i32);
pc = 152; continue 'run;
}
104 => {
s0i = l4i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLowSurrogate", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 127; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1i = l3i;
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "codePointAt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0i = 2i32;
l6i = s0i;
pc = 139; continue 'run;
}
127 => {
s0a = l0a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "codePointAt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0i = 1i32;
l6i = s0i;
pc = 139; continue 'run;
}
139 => {
s0i = l5i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m5, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 155; continue 'run; }
pc = 147; continue 'run;
}
147 => {
s0i = l3i;
s1i = l6i;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
pc = 152; continue 'run;
}
152 => {
pc = 70; continue 'run;
}
155 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/ExceptionInInitializerError", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigException"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigException")?;
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l0a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("java/io/File") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "java/net/URL", "toURI", "()Ljava/net/URI;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/net/URI;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
12 => {
l1a = s0a.take();
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/net/URL", "getPath", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
25 => {
l1a = s0a.take();
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/net/URL", "getPath", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/URISyntaxException") { s0a = Some(thrown.0); pc = 12; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 25; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/DataOutputStream")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/io/DataOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s2a = None;
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = l0a.clone();
s1a = Some(rt.intern(".json"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s1a = Some(rt.intern(".conf"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l0a.clone();
s1a = Some(rt.intern(".properties"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "PROPERTIES", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigImplUtil",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equalsHandlingNull", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isC0Control", descriptor: "(I)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "renderJsonString", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "renderStringUnquotedIfPossible", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWhitespace", descriptor: "(I)Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unicodeTrim", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "extractInitializerError", descriptor: "(Ljava/lang/ExceptionInInitializerError;)Lcom/typesafe/config/ConfigException;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "urlToFile", descriptor: "(Ljava/net/URL;)Ljava/io/File;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "joinPath", descriptor: "([Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "joinPath", descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/List<Ljava/lang/String;>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "splitPath", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readOrigin", descriptor: "(Ljava/io/ObjectInputStream;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeOrigin", descriptor: "(Ljava/io/ObjectOutputStream;Lcom/typesafe/config/ConfigOrigin;)V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCamelCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "underscoreMappings", descriptor: "(I)C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "envVariableAsProperty", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "syntaxFromExtension", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigSyntax;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
