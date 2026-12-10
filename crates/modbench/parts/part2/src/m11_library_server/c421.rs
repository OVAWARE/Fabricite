#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s1f = f32::from_bits(0x3d25aee6);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0f = l0f;
s0d = s0f as f64;
s1d = f64::from_bits(0x3fac28f5c28f5c29);
s0d = s0d + s1d;
s1d = f64::from_bits(0x3ff0e147ae147ae1);
s0d = s0d / s1d;
s1d = f64::from_bits(0x4003333333333333);
s0d = rt.invoke(Call::Static, "java/lang/Math", "pow", "(DD)D", &[Value::D(s0d), Value::D(s1d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
25 => {
s0f = l0f;
s1f = f32::from_bits(0x414eb852);
s0f = s0f / s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s1f = f32::from_bits(0x3b4d2e1c);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0d = f64::from_bits(0x3ff0e147ae147ae1);
s1f = l0f;
s1d = s1f as f64;
s2d = f64::from_bits(0x3fdaaaaaaaaaaaab);
s1d = rt.invoke(Call::Static, "java/lang/Math", "pow", "(DD)D", &[Value::D(s1d), Value::D(s2d)])?.d();
s0d = s0d * s1d;
s1d = f64::from_bits(0x3fac28f5c28f5c29);
s0d = s0d - s1d;
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
25 => {
s0f = f32::from_bits(0x414eb852);
s1f = l0f;
s0f = s0f * s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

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
s1i = 24i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 16i32;
s0i = s0i.wrapping_shr(s1i as u32);
s1i = 255i32;
s0i = s0i & s1i;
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
s1i = 8i32;
s0i = s0i.wrapping_shr(s1i as u32);
s1i = 255i32;
s0i = s0i & s1i;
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
s1i = 255i32;
s0i = s0i & s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 255i32;
s0i = s0i & s1i;
s1i = 24i32;
s0i = s0i.wrapping_shl(s1i as u32);
s1i = l1i;
s2i = 255i32;
s1i = s1i & s2i;
s2i = 16i32;
s1i = s1i.wrapping_shl(s2i as u32);
s0i = s0i | s1i;
s1i = l2i;
s2i = 255i32;
s1i = s1i & s2i;
s2i = 8i32;
s1i = s1i.wrapping_shl(s2i as u32);
s0i = s0i | s1i;
s1i = l3i;
s2i = 255i32;
s1i = s1i & s2i;
s0i = s0i | s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = -16777216i32;
s0i = s0i | s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 16777215i32;
s0i = s0i & s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s0f)]))?.i();
s1f = l1f;
s1i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s1f)]))?.i();
s2f = l2f;
s2i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s2f)]))?.i();
s3f = l3f;
s3i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s3f)]))?.i();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m11, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 255i32;
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s1f)]))?.i();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s2i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s2f)]))?.i();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s3i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s3f)]))?.i();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m11, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s0f)]))?.i();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s1f)]))?.i();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s2i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s2f)]))?.i();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s3i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m59, &[Value::F(s3f)]))?.i();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m11, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2i = l0i;
s2f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m61, &[Value::I(s2i)]))?.f();
s3i = l0i;
s3f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m62, &[Value::I(s3i)]))?.f();
s4i = l0i;
s4f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m63, &[Value::I(s4i)]))?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5f: f32 = 0f32;
let mut s5i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector4f")?;
s1a = s0a.clone(); 
s2i = l0i;
s2f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m61, &[Value::I(s2i)]))?.f();
s3i = l0i;
s3f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m62, &[Value::I(s3i)]))?.f();
s4i = l0i;
s4f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m63, &[Value::I(s4i)]))?.f();
s5i = l0i;
s5f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m60, &[Value::I(s5i)]))?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c14::m9"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s1f = f32::from_bits(0x437f0000);
s0f = s0f * s1f;
s0i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m4, &[Value::F(s0f)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m7, &[Value::I(s0i)]))?.i();
s0f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m64, &[Value::I(s0i)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m8, &[Value::I(s0i)]))?.i();
s0f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m64, &[Value::I(s0i)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m9, &[Value::I(s0i)]))?.i();
s0f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m64, &[Value::I(s0i)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m10, &[Value::I(s0i)]))?.i();
s0f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m64, &[Value::I(s0i)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0f = s0i as f32;
s1f = f32::from_bits(0x437f0000);
s0f = s0f / s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 34; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = l1i;
s0f = s0i as f32;
s1f = f32::from_bits(0x447fc000);
s0f = s0f / s1f;
l2f = s0f;
s0a = l0a.clone();
s1i = l1i;
s2f = l2f;
s2f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m2, &[Value::F(s2f)]))?.f();
s3f = f32::from_bits(0x437f0000);
s2f = s2f * s3f;
s2i = rt.invoke(Call::Static, "java/lang/Math", "round", "(F)I", &[Value::F(s2f)])?.i();
s2i = (s2i as i8) as i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
34 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 34; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = l1i;
s0f = s0i as f32;
s1f = f32::from_bits(0x437f0000);
s0f = s0f / s1f;
l2f = s0f;
s0a = l0a.clone();
s1i = l1i;
s2f = l2f;
s2f = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m1, &[Value::F(s2f)]))?.f();
s3f = f32::from_bits(0x447fc000);
s2f = s2f * s3f;
s2i = rt.invoke(Call::Static, "java/lang/Math", "round", "(F)I", &[Value::F(s2f)])?.i();
s2i = (s2i as i16) as i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
34 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 256i32;
s0a = rt.new_array(b'S', s0i)?;
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c421::m69, descriptor: "([S)V", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[S")?;
rt.put_static("net/minecraft/util/ARGB", "SRGB_TO_LINEAR", Value::R(s0a.clone()))?;
s0i = 1024i32;
s0a = rt.new_array(b'B', s0i)?;
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c421::m68, descriptor: "([B)V", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[B")?;
rt.put_static("net/minecraft/util/ARGB", "LINEAR_TO_SRGB", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/ARGB",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeSrgbToLinear", descriptor: "(F)F", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeLinearToSrgb", descriptor: "(F)F", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "srgbToLinearChannel", descriptor: "(I)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "linearToSrgbChannel", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "meanLinear", descriptor: "(IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "linearChannelMean", descriptor: "(IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alpha", descriptor: "(I)I", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "red", descriptor: "(I)I", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "green", descriptor: "(I)I", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "blue", descriptor: "(I)I", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "color", descriptor: "(IIII)I", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "color", descriptor: "(III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "color", descriptor: "(Lnet/minecraft/world/phys/Vec3;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addRgb", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addRgb", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addRgb", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtractRgb", descriptor: "(Ljava/lang/Integer;Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtractRgb", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtractRgb", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiplyAlpha", descriptor: "(IF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(IF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(IFFF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(Lorg/joml/Vector3fc;F)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(Lorg/joml/Vector4fc;F)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(Lorg/joml/Vector3fc;FFF)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(Lorg/joml/Vector4fc;FFF)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleRGB", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "greyscale", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "greyscale", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "greyscale", descriptor: "(Lorg/joml/Vector4fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaBlend", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaBlend", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector4fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaBlend", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaBlendChannel", descriptor: "(IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaBlendChannel", descriptor: "(FFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "srgbLerp", descriptor: "(FII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "srgbLerp", descriptor: "(FLorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "srgbLerp", descriptor: "(FLorg/joml/Vector4fc;Lorg/joml/Vector4fc;)Lorg/joml/Vector4fc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "linearLerp", descriptor: "(FII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "opaque", descriptor: "(I)I", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transparent", descriptor: "(I)I", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "color", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "color", descriptor: "(FI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "white", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "white", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "black", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "black", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gray", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "colorFromFloat", descriptor: "(FFFF)I", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "colorFromVector3f", descriptor: "(Lorg/joml/Vector3fc;)I", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "colorFromVector4f", descriptor: "(Lorg/joml/Vector4fc;)I", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "vector3fFromRGB24", descriptor: "(I)Lorg/joml/Vector3f;", is_static: true, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "vector4fFromARGB32", descriptor: "(I)Lorg/joml/Vector4f;", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setVector4fFromARGB32", descriptor: "(Lorg/joml/Vector4f;I)Lorg/joml/Vector4f;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "average", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "as8BitChannel", descriptor: "(F)I", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alphaFloat", descriptor: "(I)F", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "redFloat", descriptor: "(I)F", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "greenFloat", descriptor: "(I)F", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "blueFloat", descriptor: "(I)F", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from8BitChannel", descriptor: "(I)F", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toABGR", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromABGR", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setBrightness", descriptor: "(IF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "([B)V", is_static: true, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "([S)V", is_static: true, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "LINEAR_CHANNEL_DEPTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SRGB_TO_LINEAR", descriptor: "[S", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LINEAR_TO_SRGB", descriptor: "[B", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
