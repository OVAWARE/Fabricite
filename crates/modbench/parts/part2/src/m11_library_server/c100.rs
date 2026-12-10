#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("net/minecraft/core/Vec3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("net/minecraft/core/Vec3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("net/minecraft/core/Vec3i", "z", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/core/Vec3i"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/core/Vec3i")?;
l2a = s0a.take();
pc = 24; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 61; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 61; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 61; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = 1i32;
pc = 62; continue 'run;
}
61 => {
s0i = 0i32;
pc = 62; continue 'run;
}
62 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 31i32;
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
s1i = 31i32;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 42; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
32 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
42 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Vec3i", "x", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Vec3i", "y", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Vec3i", "z", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("net/minecraft/core/Vec3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("net/minecraft/core/Vec3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("net/minecraft/core/Vec3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l2i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = l3i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l3i;
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "offset", "(III)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s1i = s1i.wrapping_neg();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s2i = s2i.wrapping_neg();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s3i = s3i.wrapping_neg();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "offset", "(III)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = 1i32;
if s0i != s1i { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
7 => {
s0i = l1i;
if s0i != 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.get_static("net/minecraft/core/Vec3i", "ZERO", "Lnet/minecraft/core/Vec3i;")?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s2i = s2i.wrapping_mul(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l1i;
s3i = s3i.wrapping_mul(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l1i;
s4i = s4i.wrapping_mul(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s2i = s2i.wrapping_mul(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_mul(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l3i;
s4i = s4i.wrapping_mul(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "above", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "below", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "north", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "south", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "west", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "east", "(I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepX", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_mul(s4i);
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepY", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l2i;
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepZ", "()I", &[Value::R(s5a.clone())])?.i();
s6i = l2i;
s5i = s5i.wrapping_mul(s6i);
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = l1a.clone();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = l2i;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
l3i = s0i;
s0a = l1a.clone();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 30; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0i = l2i;
pc = 31; continue 'run;
}
30 => {
s0i = 0i32;
pc = 31; continue 'run;
}
31 => {
l4i = s0i;
s0a = l1a.clone();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = l2i;
pc = 45; continue 'run;
}
44 => {
s0i = 0i32;
pc = 45; continue 'run;
}
45 => {
l5i = s0i;
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l3i;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l5i;
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_mul(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_mul(s4i);
s2i = s2i.wrapping_sub(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_mul(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s5a.clone())])?.i();
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_sub(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s5a.clone())])?.i();
s4i = s4i.wrapping_mul(s5i);
s5a = l0a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s5a.clone())])?.i();
s6a = l1a.clone();
s6i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s6a.clone())])?.i();
s5i = s5i.wrapping_mul(s6i);
s4i = s4i.wrapping_sub(s5i);
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0d = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "distSqr", "(Lnet/minecraft/core/Vec3i;)D", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.d();
s1d = l2d;
s1d = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m87, &[Value::D(s1d)]))?.d();
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = 1i32;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0d = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "distToCenterSqr", "(Lnet/minecraft/core/Position;)D", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.d();
s1d = l2d;
s1d = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m87, &[Value::D(s1d)]))?.d();
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = 1i32;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s1d = s1i as f64;
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s2d = s2i as f64;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s3d = s3i as f64;
s0d = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "distToLowCornerSqr", "(DDD)D", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "net/minecraft/core/Position", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "net/minecraft/core/Position", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "net/minecraft/core/Position", "z", "()D", &[Value::R(s3a.clone())])?.d();
s0d = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "distToCenterSqr", "(DDD)D", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11d: f64 = 0f64;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s1d = l1d;
s0d = s0d - s1d;
l7d = s0d;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s1d = l3d;
s0d = s0d - s1d;
l9d = s0d;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s1d = l5d;
s0d = s0d - s1d;
l11d = s0d;
s0d = l7d;
s1d = l7d;
s0d = s0d * s1d;
s1d = l9d;
s2d = l9d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l11d;
s2d = l11d;
s1d = s1d * s2d;
s0d = s0d + s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11d: f64 = 0f64;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = l1d;
s0d = s0d - s1d;
l7d = s0d;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = l3d;
s0d = s0d - s1d;
l9d = s0d;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s0d = s0i as f64;
s1d = l5d;
s0d = s0d - s1d;
l11d = s0d;
s0d = l7d;
s1d = l7d;
s0d = s0d * s1d;
s1d = l9d;
s2d = l9d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l11d;
s2d = l11d;
s1d = s1d * s2d;
s0d = s0d + s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
s0f = s0i as f32;
l2f = s0f;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
s0f = s0i as f32;
l3f = s0f;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
s0f = s0i as f32;
l4f = s0f;
s0f = l2f;
s1f = l3f;
s0f = s0f + s1f;
s1f = l4f;
s0f = s0f + s1f;
s0i = s0f as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
l2i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
l4i = s0i;
s0i = l2i;
s1i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
s1i = l4i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Vec3i", "x", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("net/minecraft/core/Vec3i", "x", "I", &s1a)?.i();
if s0i != s1i { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Vec3i", "z", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("net/minecraft/core/Vec3i", "z", "I", &s1a)?.i();
if s0i == s1i { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 1i32;
pc = 27; continue 'run;
}
26 => {
s0i = 0i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("net/minecraft/core/Vec3i", "x", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("net/minecraft/core/Vec3i", "y", "I", &s2a)?.i();
s3a = l0a.clone();
s3i = rt.get_field("net/minecraft/core/Vec3i", "z", "I", &s3a)?.i();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "choose", "(III)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.get_field("net/minecraft/core/Vec3i", "x", "I", &s2a)?.i();
s3a = l0a.clone();
s3i = rt.get_field("net/minecraft/core/Vec3i", "y", "I", &s3a)?.i();
s4a = l0a.clone();
s4i = rt.get_field("net/minecraft/core/Vec3i", "z", "I", &s4a)?.i();
rt.enter(crate::m10_library_joml::c113::m2, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/MoreObjects").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c104::m1"), &[Value::R(s0a.clone())]))?.r();
s1a = Some(rt.intern("x"));
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "add", "(Ljava/lang/String;I)Lcom/google/common/base/MoreObjects$ToStringHelper;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = Some(rt.intern("y"));
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "add", "(Ljava/lang/String;I)Lcom/google/common/base/MoreObjects$ToStringHelper;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = Some(rt.intern("z"));
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "add", "(Ljava/lang/String;I)Lcom/google/common/base/MoreObjects$ToStringHelper;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.concat("\u{1}, \u{1}, \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/core/Vec3i")?;
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "compareTo", "(Lnet/minecraft/core/Vec3i;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 3i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s0a = rt.invoke(Call::Static, "java/util/stream/IntStream", "of", "([I)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 3i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m87, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c100::m50, descriptor: "([I)Lnet/minecraft/core/Vec3i;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2i = rt.array_load(&s2a, s3i)?.i();
s3a = l0a.clone();
s4i = 1i32;
s3i = rt.array_load(&s3a, s4i)?.i();
s4a = l0a.clone();
s5i = 2i32;
s4i = rt.array_load(&s4a, s5i)?.i();
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "INT_STREAM", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c100::m49, descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c100::m48, descriptor: "(Lnet/minecraft/core/Vec3i;)Ljava/util/stream/IntStream;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/Vec3i", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/network/codec/ByteBufCodecs", "VAR_INT", "Lnet/minecraft/network/codec/StreamCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/core/Vec3i", name: "getX", descriptor: "()I" }, vec![]);
s2a = rt.get_static("net/minecraft/network/codec/ByteBufCodecs", "VAR_INT", "Lnet/minecraft/network/codec/StreamCodec;")?.r();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/core/Vec3i", name: "getY", descriptor: "()I" }, vec![]);
s4a = rt.get_static("net/minecraft/network/codec/ByteBufCodecs", "VAR_INT", "Lnet/minecraft/network/codec/StreamCodec;")?.r();
s5a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/core/Vec3i", name: "getZ", descriptor: "()I" }, vec![]);
s6a = rt.make_lambda("com/mojang/datafixers/util/Function3", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Construct { owner: "net/minecraft/core/Vec3i", descriptor: "(III)V" }, vec![]);
s0a = rt.invoke(Call::Static, "net/minecraft/network/codec/StreamCodec", "composite", "(Lnet/minecraft/network/codec/StreamCodec;Ljava/util/function/Function;Lnet/minecraft/network/codec/StreamCodec;Ljava/util/function/Function;Lnet/minecraft/network/codec/StreamCodec;Ljava/util/function/Function;Lcom/mojang/datafixers/util/Function3;)Lnet/minecraft/network/codec/StreamCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
rt.put_static("net/minecraft/core/Vec3i", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Vec3i")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 0i32;
s4i = 0i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("net/minecraft/core/Vec3i", "ZERO", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/Vec3i",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Comparable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "offsetCodec", descriptor: "(I)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(I)Lcom/mojang/serialization/Codec<Lnet/minecraft/core/Vec3i;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(III)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Lnet/minecraft/core/Vec3i;)I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getX", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getY", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getZ", descriptor: "()I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setX", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setY", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setZ", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(III)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(III)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closerThan", descriptor: "(Lnet/minecraft/core/Vec3i;D)Z", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closerToCenterThan", descriptor: "(Lnet/minecraft/core/Position;D)Z", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distSqr", descriptor: "(Lnet/minecraft/core/Vec3i;)D", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distToCenterSqr", descriptor: "(Lnet/minecraft/core/Position;)D", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distToCenterSqr", descriptor: "(DDD)D", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distToLowCornerSqr", descriptor: "(DDD)D", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distManhattan", descriptor: "(Lnet/minecraft/core/Vec3i;)I", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distChessboard", descriptor: "(Lnet/minecraft/core/Vec3i;)I", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "differsHorizontally", descriptor: "(Lnet/minecraft/core/Vec3i;)Z", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lnet/minecraft/core/Direction$Axis;)I", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toMutable", descriptor: "()Lorg/joml/Vector3i;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toShortString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$offsetCodec$0", descriptor: "(ILnet/minecraft/core/Vec3i;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$offsetCodec$1", descriptor: "(ILnet/minecraft/core/Vec3i;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Lnet/minecraft/core/Vec3i;)Ljava/util/stream/IntStream;", is_static: true, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "([I)Lnet/minecraft/core/Vec3i;", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/core/Vec3i;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/core/Vec3i;>;"), annotations: &[] } }, FieldInfo { name: "ZERO", descriptor: "Lnet/minecraft/core/Vec3i;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &["Ljavax/annotation/concurrent/Immutable;"],
    meta: Meta { access: 0x21, signature: Some("Ljava/lang/Object;Ljava/lang/Comparable<Lnet/minecraft/core/Vec3i;>;"), annotations: &[] },
    record: &[],
};
