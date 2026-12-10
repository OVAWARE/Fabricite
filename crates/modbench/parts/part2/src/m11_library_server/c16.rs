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
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "immutable", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m17, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "immutable", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m31, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "immutable", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m32, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "immutable", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m33, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos", "immutable", "()Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setX", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setY", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setZ", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m5, &[Value::D(s1d)]))?.i();
s2d = l3d;
s2i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m5, &[Value::D(s2d)]))?.i();
s3d = l5d;
s3i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m5, &[Value::D(s3d)]))?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s1i = rt.init("net/minecraft/core/BlockPos").and_then(|()| rt.enter(crate::m11_library_server::c18::m3, &[Value::J(s1j)]))?.i();
s2j = l1j;
s2i = rt.init("net/minecraft/core/BlockPos").and_then(|()| rt.enter(crate::m11_library_server::c18::m4, &[Value::J(s2j)]))?.i();
s3j = l1j;
s3i = rt.init("net/minecraft/core/BlockPos").and_then(|()| rt.enter(crate::m11_library_server::c18::m5, &[Value::J(s3j)]))?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = l3i;
s4i = l4i;
s5a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/AxisCycle", "cycle", "(IIILnet/minecraft/core/Direction$Axis;)I", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone())])?.i();
s2a = l1a.clone();
s3i = l2i;
s4i = l3i;
s5i = l4i;
s6a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/AxisCycle", "cycle", "(IIILnet/minecraft/core/Direction$Axis;)I", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::R(s6a.clone())])?.i();
s3a = l1a.clone();
s4i = l2i;
s5i = l3i;
s6i = l4i;
s7a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/AxisCycle", "cycle", "(IIILnet/minecraft/core/Direction$Axis;)I", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepX", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepY", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l2a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepZ", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l3i;
s2i = s2i.wrapping_add(s3i);
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l2a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "move", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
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
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepX", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l2i;
s2i = s2i.wrapping_mul(s3i);
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepY", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s3i = s3i.wrapping_mul(s4i);
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getStepZ", "()I", &[Value::R(s4a.clone())])?.i();
s5i = l2i;
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l2i;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l3i;
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s3i = s3i.wrapping_add(s4i);
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$core$Direction$Axis", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 46, 2i32 => 70, 3i32 => 94, _ => 36 }; continue 'run;
}
36 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
46 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2i = l2i;
s3i = l3i;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m12, &[Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
pc = 115; continue 'run;
}
70 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l2i;
s4i = l3i;
s2i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m12, &[Value::I(s2i), Value::I(s3i), Value::I(s4i)]))?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
pc = 115; continue 'run;
}
94 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s3a.clone())])?.i();
s4i = l2i;
s5i = l3i;
s3i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m12, &[Value::I(s3i), Value::I(s4i), Value::I(s5i)]))?.i();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "set", "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
pc = 115; continue 'run;
}
115 => {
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.enter(crate::m11_library_server::c100::m8, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c100::m9, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.enter(crate::m11_library_server::c100::m10, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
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
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
rt.enter(crate::m11_library_server::c18::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m34, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "relative", "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "relative", "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m30, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.enter(crate::m11_library_server::c18::m29, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m28, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m27, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m26, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m25, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m24, &[Value::R(s0a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.enter(crate::m11_library_server::c18::m23, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
s0a = rt.enter(crate::m11_library_server::c18::m22, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m21, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m20, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_server::c18::m18, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "multiply", "(I)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m11_library_server::c18::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "offset", "(III)Lnet/minecraft/core/BlockPos;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setZ", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setY", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/BlockPos$MutableBlockPos", "setX", "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/BlockPos$MutableBlockPos",
    super_name: "net/minecraft/core/BlockPos",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(III)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDD)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(III)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lnet/minecraft/world/level/block/Rotation;)Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DDD)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(J)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lnet/minecraft/core/AxisCycle;III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setWithOffset", descriptor: "(Lnet/minecraft/core/Vec3i;Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setWithOffset", descriptor: "(Lnet/minecraft/core/Vec3i;III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setWithOffset", descriptor: "(Lnet/minecraft/core/Vec3i;Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "move", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "move", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "move", descriptor: "(III)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "move", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(Lnet/minecraft/core/Direction$Axis;II)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setX", descriptor: "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setY", descriptor: "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setZ", descriptor: "(I)Lnet/minecraft/core/BlockPos$MutableBlockPos;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "immutable", descriptor: "()Lnet/minecraft/core/BlockPos;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction$Axis;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "east", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "west", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "south", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "north", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "above", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(III)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setZ", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setY", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setX", descriptor: "(I)Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
