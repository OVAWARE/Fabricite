#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s2a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s2i)])?.r();
s3a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[B")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[I")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2j = l2j;
s2a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s2j)])?.r();
s3a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[J")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 57; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l1i;
if s0i == 0 { pc = 40; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(", Length: 0"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
s0a = l3a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1i = 0i32;
s2a = l2a.clone();
rt.invoke(Call::Static, "java/lang/reflect/Array", "set", "(Ljava/lang/Object;ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Array", "getLength", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l1i;
s1i = l4i;
if s0i > s1i { pc = 73; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0i = l1i;
if s0i >= 0 { pc = 110; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(", Length: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l4i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
110 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = 0i32;
s3i = l1i;
s4a = l3a.clone();
s5i = l4i;
s4a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m9_library_commons_lang3::c8::m400, descriptor: "(Ljava/lang/Class;I)Ljava/lang/Object;", is_static: true }, vec![Value::R(s4a.clone()), Value::I(s5i)]);
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m38, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1i = l1i;
s2a = l2a.clone();
rt.invoke(Call::Static, "java/lang/reflect/Array", "set", "(Ljava/lang/Object;ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0i = l1i;
s1i = l4i;
if s0i >= s1i { pc = 154; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l5a.clone();
s3i = l1i;
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
s4i = l4i;
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 154; continue 'run;
}
154 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s3i = l2i;
s4i = l3i;
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m39, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
pc = 15; continue 'run;
}
14 => {
s0a = None;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Array", "getLength", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m65, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m121(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m117, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m205(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m211, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = rt.check_cast(s0a.take(), "[B")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m209(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m211, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = rt.check_cast(s0a.take(), "[I")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m210(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m211, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = rt.check_cast(s0a.take(), "[J")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m211(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m65, &[Value::R(s0a.clone())]))?.i();
l2i = s0i;
s0i = l1i;
if s0i < 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = l1i;
s1i = l2i;
if s0i < s1i { pc = 50; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(", Length: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l3a.clone();
s3i = 0i32;
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0i = l1i;
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i >= s1i { pc = 93; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l3a.clone();
s3i = l1i;
s4i = l2i;
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
s5i = 1i32;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 93; continue 'run;
}
93 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m279(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "setAll", "([Ljava/lang/Object;Ljava/util/function/IntFunction;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m400(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m401(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_array(b'Z', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_BOOLEAN_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Boolean", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_BOOLEAN_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'B', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_BYTE_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Byte", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_BYTE_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'C', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_CHAR_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Character", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_CHARACTER_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Class", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_CLASS_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'D', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_DOUBLE_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Double", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_DOUBLE_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/reflect/Field", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_FIELD_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'F', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_FLOAT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Float", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_FLOAT_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_INT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Integer", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_INTEGER_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'J', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_LONG_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Long", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_LONG_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/reflect/Method", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_METHOD_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'S', s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_SHORT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Short", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_SHORT_OBJECT_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_STRING_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Throwable", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_THROWABLE_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "EMPTY_TYPE_ARRAY", Value::R(s0a.clone()))?;
s0i = 2147483639i32;
rt.put_static("org/apache/commons/lang3/ArrayUtils", "SOFT_MAX_ARRAY_LENGTH", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/ArrayUtils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "add", descriptor: "([ZZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([ZIZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([BB)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([BIB)[B", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([CC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([CIC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([DD)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([DID)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([FF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([FIF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([II)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([III)[I", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([JIJ)[J", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([JJ)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;ILjava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Object;ILjava/lang/Object;Ljava/lang/Class<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([SIS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([SS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;ILjava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;ITT;)[TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([Z[Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([B[B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([C[C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([D[D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([F[F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([I[I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([J[J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([S[S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([ZZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([BB)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([CC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([DD)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([FF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([II)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([JJ)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([SS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addFirst", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "arraycopy", descriptor: "(Ljava/lang/Object;IIILjava/util/function/Function;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;IIILjava/util/function/Function<Ljava/lang/Integer;TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "arraycopy", descriptor: "(Ljava/lang/Object;IIILjava/util/function/Supplier;)Ljava/lang/Object;", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;IIILjava/util/function/Supplier<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "arraycopy", descriptor: "(Ljava/lang/Object;ILjava/lang/Object;II)Ljava/lang/Object;", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;ITT;II)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([ZZ)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([BB)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([CC)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([DD)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([DDD)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([FF)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([JJ)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([SS)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "([I[I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyArrayGrow1", descriptor: "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Object;Ljava/lang/Class<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;I)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([Ljava/lang/Object;ILjava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;ITT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getComponentType", descriptor: "([Ljava/lang/Object;)Ljava/lang/Class;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;)Ljava/lang/Class<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLength", descriptor: "(Ljava/lang/Object;)I", is_static: true, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "(Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "increment", descriptor: "(Ljava/util/Map;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Map<TK;Lorg/apache/commons/lang3/mutable/MutableInt;>;TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([ZZ)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([ZZI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([BB)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([BBI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([CC)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([CCI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([DD)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([DDD)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([DDI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([DDID)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([FF)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([FFI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([II)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([III)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([JJ)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([JJI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;I)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([SS)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexesOf", descriptor: "([SSI)Ljava/util/BitSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([ZZ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([ZZI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([BBI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([CCI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([DD)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([DDD)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([DDI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([DDID)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([FF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([FFI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([JJI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([SS)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([SSI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[Z[Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[B[B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[C[C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[D[D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[F[F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[I[I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[J[J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[S[S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insert", descriptor: "(I[Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>(I[TT;[TT;)[TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "isArrayEmpty", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isArrayIndexValid", descriptor: "([Ljava/lang/Object;I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;I)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([Z)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([C)Z", is_static: true, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([F)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([J)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "([S)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEquals", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([Z)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([F)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([J)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([S)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "([Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([Z[Z)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([B[B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([C[C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([D[D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([F[F)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([I[I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([J[J)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameLength", descriptor: "([S[S)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSameType", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([Z)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([F)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([J)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([S)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([Ljava/lang/Comparable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/Comparable<-TT;>;>([TT;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isSorted", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Ljava/util/Comparator<TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([ZZ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([ZZI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([BBI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([CCI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([DD)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([DDD)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([DDI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([DDID)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([FF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([FFI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([JJI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([SS)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([SSI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "([Ljava/lang/Object;Ljava/lang/Class;Lorg/apache/commons/lang3/function/FailableFunction;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;E:Ljava/lang/Throwable;>([TT;Ljava/lang/Class<TR;>;Lorg/apache/commons/lang3/function/FailableFunction<-TT;+TR;TE;>;)[TR;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "max0", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newInstance", descriptor: "(Ljava/lang/Class;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;I)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullTo", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Boolean;)[Ljava/lang/Boolean;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Byte;)[Ljava/lang/Byte;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Character;)[Ljava/lang/Character;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Class;)[Ljava/lang/Class;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("([Ljava/lang/Class<*>;)[Ljava/lang/Class<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Double;)[Ljava/lang/Double;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Float;)[Ljava/lang/Float;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Integer;)[Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Long;)[Ljava/lang/Long;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Short;)[Ljava/lang/Short;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullToEmpty", descriptor: "([Ljava/lang/Object;Ljava/lang/Class;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Ljava/lang/Class<[TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "random", descriptor: "()Ljava/util/concurrent/ThreadLocalRandom;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([ZI)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([BI)[B", is_static: true, code: Some(m205 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([CI)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([DI)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([FI)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([II)[I", is_static: true, code: Some(m209 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([JI)[J", is_static: true, code: Some(m210 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: Some(m211 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([SI)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;I)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([Z[I)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([B[I)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([C[I)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([D[I)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([F[I)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([I[I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([J[I)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;[I)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x88, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([S[I)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "([Ljava/lang/Object;[I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;[I)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([ZZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([BB)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([CC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([DD)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([FF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([II)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([JJ)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([SS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurences", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;TT;)[TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([ZZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([BB)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([CC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([DD)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([FF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([II)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([JJ)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([SS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAllOccurrences", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAt", descriptor: "(Ljava/lang/Object;Ljava/util/BitSet;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([ZZ)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([BB)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([CC)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([DD)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([FF)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([II)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([JJ)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([SS)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElement", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Ljava/lang/Object;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([Z[Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([B[B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([C[C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([D[D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([F[F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([I[I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([J[J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([S[S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;[TT;)[TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([Z)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([ZII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([D)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([DII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([JII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([S)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([SII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAll", descriptor: "([Ljava/lang/Object;Ljava/util/function/IntFunction;)[Ljava/lang/Object;", is_static: true, code: Some(m279 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Ljava/util/function/IntFunction<+TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "setAll", descriptor: "([Ljava/lang/Object;Ljava/util/function/Supplier;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Ljava/util/function/Supplier<+TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([ZI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([ZIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([BI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([BIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([CI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([DI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([DIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([FI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([FIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([IIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([JI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([JIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([Ljava/lang/Object;I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([Ljava/lang/Object;III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([SI)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shift", descriptor: "([SIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([Z)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([ZLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([BLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([CLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([D)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([DLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([FLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([ILjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([JLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([Ljava/lang/Object;Ljava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([S)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([SLjava/util/Random;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startsWith", descriptor: "([B[B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([ZII)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([BII)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([CII)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([DII)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([FII)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([III)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([JII)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([SII)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subarray", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;II)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([ZII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([ZIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([BIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([DII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([DIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([FIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([IIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([JII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([JIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([SII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([SIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMap", descriptor: "([Ljava/lang/Object;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("([Ljava/lang/Object;)Ljava/util/Map<Ljava/lang/Object;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([Z)[Ljava/lang/Boolean;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([B)[Ljava/lang/Byte;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([C)[Ljava/lang/Character;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([D)[Ljava/lang/Double;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([F)[Ljava/lang/Float;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([I)[Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([J)[Ljava/lang/Long;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toObject", descriptor: "([S)[Ljava/lang/Short;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Boolean;)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Boolean;Z)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Byte;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Byte;B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Character;)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Character;C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Double;)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Double;D)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Float;)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Float;F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Integer;)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Integer;I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Long;)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Long;J)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Short;)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPrimitive", descriptor: "([Ljava/lang/Short;S)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toStringArray", descriptor: "([Ljava/lang/Object;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toStringArray", descriptor: "([Ljava/lang/Object;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$toStringArray$0", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$7", descriptor: "([SI)Ljava/lang/Short;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$6", descriptor: "([JI)Ljava/lang/Long;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$5", descriptor: "([II)Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$4", descriptor: "([FI)Ljava/lang/Float;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$3", descriptor: "([DI)Ljava/lang/Double;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$2", descriptor: "([CI)Ljava/lang/Character;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$1", descriptor: "([BI)Ljava/lang/Byte;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toObject$0", descriptor: "([ZI)Ljava/lang/Boolean;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$8", descriptor: "(Ljava/lang/Class;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$7", descriptor: "(Ljava/lang/Integer;)[S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$6", descriptor: "(Ljava/lang/Integer;)[J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$5", descriptor: "(Ljava/lang/Integer;)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$4", descriptor: "(Ljava/lang/Integer;)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$3", descriptor: "(Ljava/lang/Integer;)[D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$2", descriptor: "(Ljava/lang/Integer;)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$1", descriptor: "(Ljava/lang/Integer;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$subarray$0", descriptor: "(Ljava/lang/Integer;)[Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$0", descriptor: "(Lorg/apache/commons/lang3/function/FailableFunction;[Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$increment$0", descriptor: "(Ljava/lang/Object;)Lorg/apache/commons/lang3/mutable/MutableInt;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$containsAny$1", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$containsAny$0", descriptor: "([II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$addAll$0", descriptor: "(Ljava/lang/Class;[Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$0", descriptor: "(Ljava/lang/Class;I)Ljava/lang/Object;", is_static: true, code: Some(m400 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m401 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_BOOLEAN_ARRAY", descriptor: "[Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_BOOLEAN_OBJECT_ARRAY", descriptor: "[Ljava/lang/Boolean;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_BYTE_ARRAY", descriptor: "[B", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_BYTE_OBJECT_ARRAY", descriptor: "[Ljava/lang/Byte;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_CHAR_ARRAY", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_CHARACTER_OBJECT_ARRAY", descriptor: "[Ljava/lang/Character;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_CLASS_ARRAY", descriptor: "[Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("[Ljava/lang/Class<*>;"), annotations: &[] } }, FieldInfo { name: "EMPTY_DOUBLE_ARRAY", descriptor: "[D", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_DOUBLE_OBJECT_ARRAY", descriptor: "[Ljava/lang/Double;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_FIELD_ARRAY", descriptor: "[Ljava/lang/reflect/Field;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_FLOAT_ARRAY", descriptor: "[F", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_FLOAT_OBJECT_ARRAY", descriptor: "[Ljava/lang/Float;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_INT_ARRAY", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_INTEGER_OBJECT_ARRAY", descriptor: "[Ljava/lang/Integer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_LONG_ARRAY", descriptor: "[J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_LONG_OBJECT_ARRAY", descriptor: "[Ljava/lang/Long;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_METHOD_ARRAY", descriptor: "[Ljava/lang/reflect/Method;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_OBJECT_ARRAY", descriptor: "[Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SHORT_ARRAY", descriptor: "[S", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SHORT_OBJECT_ARRAY", descriptor: "[Ljava/lang/Short;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_STRING_ARRAY", descriptor: "[Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_THROWABLE_ARRAY", descriptor: "[Ljava/lang/Throwable;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_TYPE_ARRAY", descriptor: "[Ljava/lang/reflect/Type;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INDEX_NOT_FOUND", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SOFT_MAX_ARRAY_LENGTH", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x9, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
