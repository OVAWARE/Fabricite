#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1f = s1i as f32;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2f = s2i as f32;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "set", "(FF)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1d = s1i as f64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2d = s2i as f64;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2d", "set", "(DD)Lorg/joml/Vector2d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2i", "set", "(II)Lorg/joml/Vector2i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1j = s1i as i64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2j = s2i as i64;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2L", "set", "(JJ)Lorg/joml/Vector2L;", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1i = s1d as i32;
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1i = s1d as i32;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s1i = s1d as i32;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m65, &[Value::D(s1d), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m65, &[Value::D(s1d), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m65, &[Value::D(s1d), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m64, &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m64, &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l2i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m64, &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
s2i = 0i32;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 2i32;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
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
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.array_load(&s1a, s2i)?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "NO_UNSAFE", "Z")?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Not supported when using joml.nounsafe"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s1j = l1j;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c21::m103"), &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 28, 1i32 => 33, 2i32 => 38, _ => 43 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
33 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
43 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 28, 1i32 => 36, 2i32 => 44, _ => 52 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
pc = 60; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
pc = 60; continue 'run;
}
44 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
pc = 60; continue 'run;
}
52 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
60 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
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
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "get", "([II)[I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = l2i;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "x", "I", &s2a)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "NO_UNSAFE", "Z")?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Not supported when using joml.nounsafe"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s1j = l1j;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c21::m67"), &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "sub", "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "sub", "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "add", "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "add", "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "mul", "(ILorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "mul", "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "mul", "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_mul(s2i);
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "div", "(FLorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1f = l1f;
s0f = s0f / s1f;
l3f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1f = s1i as f32;
s2f = l3f;
s1f = s1f * s2f;
s1i = s1f as i32;
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s1f = s1i as f32;
s2f = l3f;
s1f = s1f * s2f;
s1i = s1f as i32;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s1f = s1i as f32;
s2f = l3f;
s1f = s1f * s2f;
s1i = s1f as i32;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "div", "(ILorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2i = l1i;
s1i = rt.idiv(s1i, s2i)?;
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2i = l1i;
s1i = rt.idiv(s1i, s2i)?;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2i = l1i;
s1i = rt.idiv(s1i, s2i)?;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s0j = s0i as i64;
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s1j = s1i as i64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s1j = s1i as i64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s0j = s0i as i64;
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s1j = s1i as i64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s1j = s1i as i64;
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s0f = s0j as f32;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l2i;
s0j = s0i as i64;
s1i = l2i;
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l3i;
s1j = s1i as i64;
s2i = l3i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1i = l4i;
s1j = s1i as i64;
s2i = l4i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s0f = s0j as f32;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1i = l3i;
s0i = s0i.wrapping_sub(s1i);
l6i = s0i;
s0i = l4i;
s0j = s0i as i64;
s1i = l4i;
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l5i;
s1j = s1i as i64;
s2i = l5i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1i = l6i;
s1j = s1i as i64;
s2i = l6i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s0f = s0j as f32;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "x", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "y", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "z", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
s0j = s0i as i64;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "x", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s1i = l2i;
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "y", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
s1i = l3i;
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "org/joml/Vector3i", "z", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
s0j = s0i as i64;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l2i;
s0j = s0i as i64;
s1i = l2i;
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l3i;
s1j = s1i as i64;
s2i = l3i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1i = l4i;
s1j = s1i as i64;
s2i = l4i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1i = l3i;
s0i = s0i.wrapping_sub(s1i);
l6i = s0i;
s0i = l4i;
s0j = s0i as i64;
s1i = l4i;
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l5i;
s1j = s1i as i64;
s2i = l5i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
s1i = l6i;
s1j = s1i as i64;
s2i = l6i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0j = s0j.wrapping_add(s1j);
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/Options", "NUMBER_FORMAT", "Ljava/text/NumberFormat;")?.r();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "toString", "(Ljava/text/NumberFormat;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m12, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "x", "I", &s2a)?.i();
s2j = s2i as i64;
s1a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(J)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::J(s2j)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s2j = s2i as i64;
s1a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(J)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::J(s2j)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
s2j = s2i as i64;
s1a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(J)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::J(s2j)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m81(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1i = rt.invoke(Call::Interface, "java/io/ObjectInput", "readInt", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/io/ObjectInput", "readInt", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/io/ObjectInput", "readInt", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "negate", "(Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1i = s1i.wrapping_neg();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s1i = s1i.wrapping_neg();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s1i = s1i.wrapping_neg();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "min", "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s2a.clone())])?.i();
if s1i >= s2i { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
pc = 27; continue 'run;
}
21 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
pc = 27; continue 'run;
}
27 => {
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s2a.clone())])?.i();
if s1i >= s2i { pc = 51; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
pc = 57; continue 'run;
}
51 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
pc = 57; continue 'run;
}
57 => {
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
if s1i >= s2i { pc = 81; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
pc = 87; continue 'run;
}
81 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
pc = 87; continue 'run;
}
87 => {
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "max", "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s2a.clone())])?.i();
if s1i <= s2i { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
pc = 27; continue 'run;
}
21 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
pc = 27; continue 'run;
}
27 => {
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s2a.clone())])?.i();
if s1i <= s2i { pc = 51; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
pc = 57; continue 'run;
}
51 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
pc = 57; continue 'run;
}
57 => {
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
if s1i <= s2i { pc = 81; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
pc = 87; continue 'run;
}
81 => {
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
pc = 87; continue 'run;
}
87 => {
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l1f = s0f;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l2f = s0f;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l3f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 41; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0f = l1f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
41 => {
s0f = l2f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 49; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
49 => {
s0i = 2i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l1f = s0f;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l2f = s0f;
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s0i)]))?.i();
s0f = s0i as f32;
l3f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 41; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0f = l1f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
41 => {
s0f = l2f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 49; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
49 => {
s0i = 2i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3i", "absolute", "(Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m35, &[Value::I(s1i)]))?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 31i32;
l1i = s0i;
s0i = 1i32;
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0a.is_some() { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/joml/Vector3i")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.get_field("org/joml/Vector3i", "x", "I", &s1a)?.i();
if s0i == s1i { pc = 44; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
44 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.get_field("org/joml/Vector3i", "y", "I", &s1a)?.i();
if s0i == s1i { pc = 57; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
57 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.get_field("org/joml/Vector3i", "z", "I", &s1a)?.i();
if s0i == s1i { pc = 70; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
70 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0i = rt.get_field("org/joml/Vector3i", "x", "I", &s0a)?.i();
s1i = l1i;
if s0i == s1i { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "y", "I", &s0a)?.i();
s1i = l2i;
if s0i == s1i { pc = 20; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
20 => {
s0a = l0a.clone();
s0i = rt.get_field("org/joml/Vector3i", "z", "I", &s0a)?.i();
s1i = l3i;
if s0i == s1i { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
30 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Vector3i",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Vector3ic"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(III)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3ic;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2ic;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FFFI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDDI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2fc;FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3fc;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2dc;FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3dc;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()I", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "z", descriptor: "()I", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2d;)Lorg/joml/Vector2d;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2i;)Lorg/joml/Vector2i;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2L;)Lorg/joml/Vector2L;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Vector3i;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3dc;I)Lorg/joml/Vector3i;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3fc;I)Lorg/joml/Vector3i;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2ic;I)Lorg/joml/Vector3i;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(I)Lorg/joml/Vector3i;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(III)Lorg/joml/Vector3i;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([I)Lorg/joml/Vector3i;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([II)Lorg/joml/Vector3i;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Vector3i;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Vector3i;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/IntBuffer;)Lorg/joml/Vector3i;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/IntBuffer;)Lorg/joml/Vector3i;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromAddress", descriptor: "(J)Lorg/joml/Vector3i;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)I", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setComponent", descriptor: "(II)Lorg/joml/Vector3i;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/IntBuffer;)Ljava/nio/IntBuffer;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/IntBuffer;)Ljava/nio/IntBuffer;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([I)[I", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([II)[I", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getToAddress", descriptor: "(J)Lorg/joml/Vector3ic;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(III)Lorg/joml/Vector3i;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(III)Lorg/joml/Vector3i;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(I)Lorg/joml/Vector3i;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(ILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(III)Lorg/joml/Vector3i;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(IIILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(F)Lorg/joml/Vector3i;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FLorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(I)Lorg/joml/Vector3i;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(ILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "()J", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(III)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()D", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(III)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(Lorg/joml/Vector3ic;)D", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(III)D", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gridDistance", descriptor: "(Lorg/joml/Vector3ic;)J", is_static: false, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gridDistance", descriptor: "(III)J", is_static: false, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(Lorg/joml/Vector3ic;)J", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(III)J", is_static: false, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(IIIIII)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(IIIIII)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "()Lorg/joml/Vector3i;", is_static: false, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Lorg/joml/Vector3i;", is_static: false, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "(Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3i;", is_static: false, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector3ic;Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxComponent", descriptor: "()I", is_static: false, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "minComponent", descriptor: "()I", is_static: false, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "()Lorg/joml/Vector3i;", is_static: false, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "(Lorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(III)Z", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(12)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
