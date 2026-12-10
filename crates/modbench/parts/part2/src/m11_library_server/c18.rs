#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3i = l3i;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "X_OFFSET", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shl(s1i as u32);
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shr(s1i as u32);
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shl(s1i as u32);
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shr(s1i as u32);
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "Z_OFFSET", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shl(s1i as u32);
s1i = 64i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shr(s1i as u32);
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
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
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s2a.clone())])?.i();
s0j = rt.init("net/minecraft/core/BlockPos").and_then(|()| rt.enter(crate::m11_library_server::c18::m12, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 0i64;
l3j = s0j;
s0j = l3j;
s1i = l0i;
s1j = s1i as i64;
s2j = rt.get_static("net/minecraft/core/BlockPos", "PACKED_X_MASK", "J")?.j();
s1j = s1j & s2j;
s2i = rt.get_static("net/minecraft/core/BlockPos", "X_OFFSET", "I")?.i();
s1j = s1j.wrapping_shl(s2i as u32);
s0j = s0j | s1j;
l3j = s0j;
s0j = l3j;
s1i = l1i;
s1j = s1i as i64;
s2j = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_MASK", "J")?.j();
s1j = s1j & s2j;
s2i = 0i32;
s1j = s1j.wrapping_shl(s2i as u32);
s0j = s0j | s1j;
l3j = s0j;
s0j = l3j;
s1i = l2i;
s1j = s1i as i64;
s2j = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Z_MASK", "J")?.j();
s1j = s1j & s2j;
s2i = rt.get_static("net/minecraft/core/BlockPos", "Z_OFFSET", "I")?.i();
s1j = s1j.wrapping_shl(s2i as u32);
s0j = s0j | s1j;
l3j = s0j;
s0j = l3j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l3i;
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "offset", "(III)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "offset", "(III)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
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
s0a = rt.get_static("net/minecraft/core/BlockPos", "ZERO", "Lnet/minecraft/core/BlockPos;")?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s2i = s2i.wrapping_mul(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l1i;
s3i = s3i.wrapping_mul(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l1i;
s4i = s4i.wrapping_mul(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepX", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepY", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepZ", "()I", &[Value::R(s5a.clone())])?.i();
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepX", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_mul(s4i);
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepY", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l2i;
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepZ", "()I", &[Value::R(s5a.clone())])?.i();
s6i = l2i;
s5i = s5i.wrapping_mul(s6i);
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l3i;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l5i;
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 50, 2i32 => 73, 3i32 => 97, 4i32 => 120, _ => 40 }; continue 'run;
}
40 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s2a.clone())])?.i();
s2i = s2i.wrapping_neg();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s4a.clone())])?.i();
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
pc = 121; continue 'run;
}
73 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s2i = s2i.wrapping_neg();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s4i = s4i.wrapping_neg();
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
pc = 121; continue 'run;
}
97 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s4i = s4i.wrapping_neg();
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
pc = 121; continue 'run;
}
120 => {
s0a = l0a.clone();
pc = 121; continue 'run;
}
121 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_mul(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_mul(s4i);
s2i = s2i.wrapping_sub(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_mul(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s5a.clone())])?.i();
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_sub(s4i);
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l1a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s5a.clone())])?.i();
s4i = s4i.wrapping_mul(s5i);
s5a = l0a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s5a.clone())])?.i();
s6a = l1a.clone();
s6i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s6a.clone())])?.i();
s5i = s5i.wrapping_mul(s6i);
s4i = s4i.wrapping_sub(s5i);
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l1i;
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos$MutableBlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
rt.enter(crate::m11_library_server::c16::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s6i: i32 = 0i32;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s2a)?.d();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s3a.clone())])?.i();
s3f = s3i as f32;
s4f = f32::from_bits(0x3727c5ac);
s3f = s3f + s4f;
s3d = s3f as f64;
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s4a.clone())])?.i();
s4d = s4i as f64;
s5d = f64::from_bits(0x3ff0000000000000);
s4d = s4d + s5d;
s5d = f64::from_bits(0x3ee4f8b580000000);
s4d = s4d - s5d;
s2d = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m15, &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3a = l1a.clone();
s3d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s3a)?.d();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s4a.clone())])?.i();
s4f = s4i as f32;
s5f = f32::from_bits(0x3727c5ac);
s4f = s4f + s5f;
s4d = s4f as f64;
s5a = l0a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s5a.clone())])?.i();
s5d = s5i as f64;
s6d = f64::from_bits(0x3ff0000000000000);
s5d = s5d + s6d;
s6d = f64::from_bits(0x3ee4f8b580000000);
s5d = s5d - s6d;
s3d = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m15, &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s4a = l1a.clone();
s4d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s4a)?.d();
s5a = l0a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s5a.clone())])?.i();
s5f = s5i as f32;
s6f = f32::from_bits(0x3727c5ac);
s5f = s5f + s6f;
s5d = s5f as f64;
s6a = l0a.clone();
s6i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s6a.clone())])?.i();
s6d = s6i as f64;
s7d = f64::from_bits(0x3ff0000000000000);
s6d = s6d + s7d;
s7d = f64::from_bits(0x3ee4f8b580000000);
s6d = s6d - s7d;
s4d = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m15, &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "cross", "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "relative", "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "east", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "east", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "west", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "west", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "south", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "south", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "north", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "north", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "below", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "below", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "above", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "above", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "multiply", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "subtract", "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "offset", "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3i = l3i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "offset", "(III)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getX", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s0a = rt.invoke(Call::Static, "java/util/stream/IntStream", "of", "([I)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c18::m87, descriptor: "([I)Lnet/minecraft/core/BlockPos;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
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
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "INT_STREAM", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c18::m86, descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c18::m85, descriptor: "(Lnet/minecraft/core/BlockPos;)Ljava/util/stream/IntStream;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "stable", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/core/BlockPos", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/BlockPos$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c7::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/core/BlockPos", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 0i32;
s4i = 0i32;
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("net/minecraft/core/BlockPos", "ZERO", Value::R(s0a.clone()))?;
s0i = 1i32;
s1i = 30000000i32;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m45, &[Value::I(s1i)]))?.i();
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m50, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
rt.put_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", Value::I(s0i))?;
s0i = 64i32;
s1i = 2i32;
s2i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_sub(s1i);
rt.put_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", Value::I(s0i))?;
s0j = 1i64;
s1i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s0j = s0j.wrapping_shl(s1i as u32);
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
rt.put_static("net/minecraft/core/BlockPos", "PACKED_X_MASK", Value::J(s0j))?;
s0j = 1i64;
s1i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", "I")?.i();
s0j = s0j.wrapping_shl(s1i as u32);
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
rt.put_static("net/minecraft/core/BlockPos", "PACKED_Y_MASK", Value::J(s0j))?;
s0j = 1i64;
s1i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s0j = s0j.wrapping_shl(s1i as u32);
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
rt.put_static("net/minecraft/core/BlockPos", "PACKED_Z_MASK", Value::J(s0j))?;
s0i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", "I")?.i();
rt.put_static("net/minecraft/core/BlockPos", "Z_OFFSET", Value::I(s0i))?;
s0i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_Y_LENGTH", "I")?.i();
s1i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s0i = s0i.wrapping_add(s1i);
rt.put_static("net/minecraft/core/BlockPos", "X_OFFSET", Value::I(s0i))?;
s0i = 1i32;
s1i = rt.get_static("net/minecraft/core/BlockPos", "PACKED_HORIZONTAL_LENGTH", "I")?.i();
s0i = s0i.wrapping_shl(s1i as u32);
s1i = 2i32;
s0i = rt.idiv(s0i, s1i)?;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
rt.put_static("net/minecraft/core/BlockPos", "MAX_HORIZONTAL_COORDINATE", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/BlockPos",
    super_name: "net/minecraft/core/Vec3i",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(III)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(JLnet/minecraft/core/Direction;)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(JIII)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getX", descriptor: "(J)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getY", descriptor: "(J)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getZ", descriptor: "(J)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(J)Lnet/minecraft/core/BlockPos;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containing", descriptor: "(DDD)Lnet/minecraft/core/BlockPos;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containing", descriptor: "(Lnet/minecraft/core/Position;)Lnet/minecraft/core/BlockPos;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Lnet/minecraft/core/BlockPos;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Lnet/minecraft/core/BlockPos;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asLong", descriptor: "()J", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asLong", descriptor: "(III)J", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFlatIndex", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(III)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lnet/minecraft/world/level/block/Rotation;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atY", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "immutable", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mutable", descriptor: "()Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clampLocationWithin", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "randomInCube", descriptor: "(Lnet/minecraft/util/RandomSource;ILnet/minecraft/core/BlockPos;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/util/RandomSource;ILnet/minecraft/core/BlockPos;I)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "randomBetweenClosed", descriptor: "(Lnet/minecraft/util/RandomSource;IIIIIII)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/util/RandomSource;IIIIIII)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withinManhattan", descriptor: "(Lnet/minecraft/core/BlockPos;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;I)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withinClippedManhattan", descriptor: "(Lnet/minecraft/core/BlockPos;III)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;III)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withinBoxByManhattanDistance", descriptor: "(Lnet/minecraft/core/BlockPos;III)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;III)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "manhattanOrdered", descriptor: "(Lnet/minecraft/core/BlockPos;IIII)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lnet/minecraft/core/BlockPos;IIII)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosed", descriptor: "(Lnet/minecraft/world/phys/AABB;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/world/phys/AABB;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosed", descriptor: "(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosedStream", descriptor: "(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;)Ljava/util/stream/Stream<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosedStream", descriptor: "(Lnet/minecraft/world/level/levelgen/structure/BoundingBox;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/world/level/levelgen/structure/BoundingBox;)Ljava/util/stream/Stream<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosedStream", descriptor: "(Lnet/minecraft/world/phys/AABB;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/world/phys/AABB;)Ljava/util/stream/Stream<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosedStream", descriptor: "(IIIIII)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(IIIIII)Ljava/util/stream/Stream<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenClosed", descriptor: "(IIIIII)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(IIIIII)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "neighborColumn", descriptor: "(IIII)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(IIII)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spiralAround", descriptor: "(Lnet/minecraft/core/BlockPos;ILnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;ILnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos$MutableBlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "breadthFirstTraversal", descriptor: "(Lnet/minecraft/core/BlockPos;IILjava/util/function/BiConsumer;Ljava/util/function/Function;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;IILjava/util/function/BiConsumer<Lnet/minecraft/core/BlockPos;Ljava/util/function/Consumer<Lnet/minecraft/core/BlockPos;>;>;Ljava/util/function/Function<Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos$TraversalNodeStatus;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenCornersInDirection", descriptor: "(Lnet/minecraft/world/phys/AABB;Lnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/world/phys/AABB;Lnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenCornersInDirection", descriptor: "(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/core/BlockPos;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "betweenCornersInDirection", descriptor: "(IIIIIILnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(IIIIIILnet/minecraft/world/phys/Vec3;)Ljava/lang/Iterable<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(III)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$betweenCornersInDirection$0", descriptor: "(Lnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;IIIIII)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$breadthFirstTraversal$0", descriptor: "(Ljava/util/Queue;ILnet/minecraft/core/BlockPos;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$spiralAround$0", descriptor: "(Lnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;Lnet/minecraft/core/BlockPos;I)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$neighborColumn$0", descriptor: "(II[Lnet/minecraft/core/Vec3i;IIII)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$betweenClosed$0", descriptor: "(IIIIII)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$manhattanOrdered$0", descriptor: "(IIIIIII)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$randomBetweenClosed$0", descriptor: "(IILnet/minecraft/util/RandomSource;IIIII)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Lnet/minecraft/core/BlockPos;)Ljava/util/stream/IntStream;", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "([I)Lnet/minecraft/core/BlockPos;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/core/BlockPos;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/core/BlockPos;>;"), annotations: &[] } }, FieldInfo { name: "ZERO", descriptor: "Lnet/minecraft/core/BlockPos;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PACKED_HORIZONTAL_LENGTH", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PACKED_Y_LENGTH", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PACKED_X_MASK", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PACKED_Y_MASK", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PACKED_Z_MASK", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "Y_OFFSET", descriptor: "I", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "Z_OFFSET", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "X_OFFSET", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_HORIZONTAL_COORDINATE", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &["Ljavax/annotation/concurrent/Immutable;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
