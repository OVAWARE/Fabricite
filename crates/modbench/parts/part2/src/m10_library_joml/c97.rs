#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m00", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m01", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m02", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m10", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m11", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m12", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m20", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m21", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m22", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m30", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m31", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Matrix4x3f", "m32", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m00", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m01", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m02", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m10", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m11", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m12", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m20", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m21", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m22", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m30", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m31", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Matrix4x3f", "m32", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 28i32;
s1i = s1i & s2i;
rt.put_field("org/joml/Matrix4x3f", "properties", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "rotation", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m158(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l17f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l6f = s0f;
s0f = l6f;
s1f = l6f;
s0f = s0f + s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l8f = s0f;
s0f = l8f;
s1f = l8f;
s0f = s0f + s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l10f = s0f;
s0f = l10f;
s1f = l10f;
s0f = s0f + s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l12f = s0f;
s0f = l12f;
s1f = l12f;
s0f = s0f + s1f;
l13f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l14f = s0f;
s0f = l14f;
s1f = l14f;
s0f = s0f + s1f;
l15f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
l16f = s0f;
s0f = l16f;
s1f = l16f;
s0f = s0f + s1f;
l17f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m00", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l9f;
s2f = l7f;
s1f = s1f + s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m01", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l11f;
s2f = l13f;
s1f = s1f - s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m02", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l9f;
s2f = l7f;
s1f = s1f - s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m10", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l3f;
s1f = s1f - s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m11", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l15f;
s2f = l17f;
s1f = s1f + s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m12", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l13f;
s2f = l11f;
s1f = s1f + s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m20", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l15f;
s2f = l17f;
s1f = s1f - s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m21", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = l5f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m22", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m30", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m31", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "_m32", "(F)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l0a.clone();
s1i = 16i32;
rt.put_field("org/joml/Matrix4x3f", "properties", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Matrix4x3f",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Matrix4x3fc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix4x3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FFFFFFFFFFFF)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assume", descriptor: "(I)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "determineProperties", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "properties", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m00", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m01", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m02", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m10", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m11", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m12", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m20", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m21", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m22", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m30", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m31", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m32", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m00", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m01", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m02", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m10", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m11", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m12", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m20", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m21", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m22", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m30", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m31", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m32", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_properties", descriptor: "(I)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m00", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m01", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m02", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m10", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m11", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m12", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m20", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m21", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m22", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m30", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m31", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m32", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set3x3", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulGeneric", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranslation", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulOrtho", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulOrtho", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul3x3", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul3x3", descriptor: "(FFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3fc;F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3fc;FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulComponentWise", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulComponentWise", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FFFFFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/FloatBuffer;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/FloatBuffer;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromAddress", descriptor: "(J)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTransposedFromAddress", descriptor: "(J)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "determinant", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertGeneric", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrthonormal", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertGeneric", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrthonormal", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrtho", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrtho", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translation", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translation", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTranslation", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTranslation", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTranslation", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getScale", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRotation", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRotation", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnnormalizedRotation", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNormalizedRotation", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnnormalizedRotation", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNormalizedRotation", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getToAddress", descriptor: "(J)Lorg/joml/Matrix4x3fc;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposedToAddress", descriptor: "(J)Lorg/joml/Matrix4x3fc;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get3x4", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get3x4", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get3x4", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get3x4", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationInternal", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationX", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationY", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZ", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationXYZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZYX", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationYXZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationXYZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationZYX", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationYXZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m158 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScale", descriptor: "(FFFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScale", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScaleMul", descriptor: "(FFFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScaleMul", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(FFFLorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(FFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateMul", descriptor: "(FFFLorg/joml/Quaternionfc;Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateMul", descriptor: "(FFFFFFFLorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateInvert", descriptor: "(FFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateInvert", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set3x3", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPosition", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPosition", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformDirection", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformDirection", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleXY", descriptor: "(FFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleXY", descriptor: "(FF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleGeneric", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleLocal", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleLocal", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXInternal", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYInternal", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZInternal", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZInternal", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYXInternal", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZInternal", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGeneric", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGenericInternal", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslation", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslationInternal", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(Lorg/joml/Quaternionfc;FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAroundAffine", descriptor: "(Lorg/joml/Quaternionfc;FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(Lorg/joml/Quaternionfc;FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAround", descriptor: "(Lorg/joml/Quaternionfc;FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalInternal", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateGeneric", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(FFFFFFZLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(FFFFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(FFFFFFZLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(FFFFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho", descriptor: "(FFFFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoLH", descriptor: "(FFFFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoLH", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(FFFFZLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(FFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(FFFFZLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(FFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetric", descriptor: "(FFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetric", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetricLH", descriptor: "(FFFFZ)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetricLH", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2D", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2D", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2DLH", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2DLH", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho2D", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho2DLH", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAlong", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAlong", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAt", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAt", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(FFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtGeneric", descriptor: "(FFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAtLH", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAtLH", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(FFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLHGeneric", descriptor: "(FFFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGeneric", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslation", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4f;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(FLorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRow", descriptor: "(ILorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRow", descriptor: "(ILorg/joml/Vector4fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getColumn", descriptor: "(ILorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setColumn", descriptor: "(ILorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalOrthonormal", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalGeneric", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalOrthonormal", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalGeneric", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "frustumPlane", descriptor: "(ILorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4fc;FFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4fc;FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(FFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(FFFFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(FFFFLorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(FFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardCylindrical", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardSpherical", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardSpherical", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Matrix4x3fc;F)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pick", descriptor: "(FFFF[ILorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pick", descriptor: "(FFFF[I)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(FLorg/joml/Vector3fc;FFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(FLorg/joml/Vector3fc;FF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformAab", descriptor: "(FFFFFFLorg/joml/Vector3f;Lorg/joml/Vector3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformAab", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3f;Lorg/joml/Vector3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Matrix4x3fc;F)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Matrix4x3fc;FLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(FFFFFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTowards", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTowards", descriptor: "(FFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateTowards", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateTowards", descriptor: "(FFFFFFFFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZYX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesXYZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesYXZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "obliqueZ", descriptor: "(FF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "obliqueZ", descriptor: "(FFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLookAtUp", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLookAtUp", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLookAtUp", descriptor: "(FFF)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLookAtUp", descriptor: "(FFFLorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnYnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnYnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXYnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXYnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXnZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXnZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXnY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXnY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYnX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYnX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateX", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateX", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateY", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateY", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateZ", descriptor: "()Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateZ", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(48)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "m00", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m01", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m02", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m10", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m11", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m12", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m20", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m21", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m22", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m30", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m31", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m32", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "properties", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
