#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "set", "(FF)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s2d = s2f as f64;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2d", "set", "(DD)Lorg/joml/Vector2d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d)])?.r();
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector4ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector4ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector4ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1f: f32 = 0f32;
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
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector2dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector2dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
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
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l3d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l5d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 2i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m101, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 28, 1i32 => 36, 2i32 => 44, _ => 52 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
pc = 60; continue 'run;
}
36 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
pc = 60; continue 'run;
}
44 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m64, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "sub", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "sub", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "add", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "add", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "fma", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "fma", "(FLorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "x", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "x", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulAdd", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulAdd", "(FLorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l1f;
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l1f;
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "div", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l6f = s0f;
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l4f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l5f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m33", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l2f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l7f = s0f;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l4f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l5f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l2f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l4f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l5f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l2f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l4f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l5f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l2f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0i = l2i;
s1i = 2i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 42; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectAffine", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
42 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l3i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0i = l3i;
s1i = 2i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectAffine", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
46 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectAffine", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectAffine", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m30", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m31", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m32", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m33", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l6f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulProjectGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0d = f64::from_bits(0x3ff0000000000000);
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m03", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m13", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m23", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m33", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s0d = s0d / s1d;
l6d = s0d;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m30", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2d = l6d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m31", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2d = l6d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m32", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2d = l6d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(Lorg/joml/Matrix3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m81(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(Lorg/joml/Matrix3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(Lorg/joml/Matrix3x2dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3x2dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTranspose", "(Lorg/joml/Matrix3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l3i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l3i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m30", "()F", &[Value::R(s6a.clone())])?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m31", "()F", &[Value::R(s6a.clone())])?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m32", "()F", &[Value::R(s6a.clone())])?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m96(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m97(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m10", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m20", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s5d = s5f as f64;
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m30", "()D", &[Value::R(s6a.clone())])?.d();
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s0d), Value::D(s1d), Value::D(s2d)]))?.d();
s0f = s0d as f32;
l3f = s0f;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m01", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m11", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m21", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s5d = s5f as f64;
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m31", "()D", &[Value::R(s6a.clone())])?.d();
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s0d), Value::D(s1d), Value::D(s2d)]))?.d();
s0f = s0d as f32;
l4f = s0f;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m02", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m12", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m22", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s5d = s5f as f64;
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m32", "()D", &[Value::R(s6a.clone())])?.d();
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s0d), Value::D(s1d), Value::D(s2d)]))?.d();
s0f = s0d as f32;
l5f = s0f;
s0a = l2a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m30", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m31", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m32", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m102(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m104(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m30", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m31", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m32", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m106(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m107(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m108(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l3i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m109(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l3i;
s1i = 8i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionTranslation", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionGeneric", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m30", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m31", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m32", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m30", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m31", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m32", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m114(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposePosition", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposePositionGeneric", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m116(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposePosition", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "properties", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposePositionGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m119(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposePositionGeneric", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m120(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m03", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m13", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m23", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m121(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionW", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m122(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s0a.clone())])?.f();
s1f = l3f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s3f = l4f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s4a.clone())])?.f();
s5f = l5f;
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m33", "()F", &[Value::R(s6a.clone())])?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l6f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s7a.clone())])?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0f = l6f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m123(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulPositionW", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m03", "()D", &[Value::R(s0a.clone())])?.d();
s1f = l3f;
s1d = s1f as f64;
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m13", "()D", &[Value::R(s2a.clone())])?.d();
s3f = l4f;
s3d = s3f as f64;
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m23", "()D", &[Value::R(s4a.clone())])?.d();
s5f = l5f;
s5d = s5f as f64;
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m33", "()D", &[Value::R(s6a.clone())])?.d();
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s0d), Value::D(s1d), Value::D(s2d)]))?.d();
s0f = s0d as f32;
l6f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m30", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m31", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m32", "()D", &[Value::R(s7a.clone())])?.d();
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0f = l6f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulDirection", "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m126(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulDirection", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m127(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulDirection", "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m128(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulDirection", "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m129(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m130(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m131(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m132(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m10", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m20", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m11", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m21", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2f = l3f;
s2d = s2f as f64;
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m12", "()D", &[Value::R(s3a.clone())])?.d();
s4f = l4f;
s4d = s4f as f64;
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m22", "()D", &[Value::R(s5a.clone())])?.d();
s6f = l5f;
s6d = s6f as f64;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m133(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mulTransposeDirection", "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m134(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m135(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m136(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m137(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "mul", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m138(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m139(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "div", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m140(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m141(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "div", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m142(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f / s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "transform", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "transform", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationTo", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m146(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s4f = l1f;
s5f = l2f;
s6f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationTo", "(FFFFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m147(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4f = l4f;
s5a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateAxis", "(FFFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m148(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l3f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 30; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l4f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 30; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0f = l2f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m33"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 30; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1f = l2f;
s2f = l1f;
s1f = s1f * s2f;
s2a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateX", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
30 => {
s0f = l2f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 60; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0f = l4f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 60; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0f = l3f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m33"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1f = l3f;
s2f = l1f;
s1f = s1f * s2f;
s2a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateY", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
60 => {
s0f = l2f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 91; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0f = l3f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 91; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0f = l4f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m33"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s1f = l4f;
s2f = l1f;
s1f = s1f * s2f;
s2a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateZ", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
91 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4f = l4f;
s5a = l5a.clone();
s0a = rt.enter(crate::m10_library_joml::c34::m149, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m149(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l17f: f32 = 0f32;
let mut l18f: f32 = 0f32;
let mut l19f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l20f: f32 = 0f32;
let mut l21f: f32 = 0f32;
let mut l22f: f32 = 0f32;
let mut l23f: f32 = 0f32;
let mut l24f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l6f = s0f;
s0f = l6f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l2f;
s1f = l7f;
s0f = s0f * s1f;
l8f = s0f;
s0f = l3f;
s1f = l7f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l4f;
s1f = l7f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l7f;
s1f = l6f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l11f = s0f;
s0f = l11f;
s1f = l11f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l8f;
s1f = l8f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l10f;
s1f = l10f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l10f;
s1f = l11f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l8f;
s1f = l10f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l9f;
s1f = l11f;
s0f = s0f * s1f;
l19f = s0f;
s0f = l9f;
s1f = l10f;
s0f = s0f * s1f;
l20f = s0f;
s0f = l8f;
s1f = l11f;
s0f = s0f * s1f;
l21f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l22f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l23f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l24f = s0f;
s0a = l5a.clone();
s1f = l12f;
s2f = l13f;
s1f = s1f + s2f;
s2f = l15f;
s1f = s1f - s2f;
s2f = l14f;
s1f = s1f - s2f;
s2f = l22f;
s1f = s1f * s2f;
s2f = l16f;
s2f = -s2f;
s3f = l17f;
s2f = s2f + s3f;
s3f = l16f;
s2f = s2f - s3f;
s3f = l17f;
s2f = s2f + s3f;
s3f = l23f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l19f;
s3f = l18f;
s2f = s2f + s3f;
s3f = l18f;
s2f = s2f + s3f;
s3f = l19f;
s2f = s2f + s3f;
s3f = l24f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1f = l17f;
s2f = l16f;
s1f = s1f + s2f;
s2f = l16f;
s1f = s1f + s2f;
s2f = l17f;
s1f = s1f + s2f;
s2f = l22f;
s1f = s1f * s2f;
s2f = l14f;
s3f = l15f;
s2f = s2f - s3f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l23f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l20f;
s3f = l20f;
s2f = s2f + s3f;
s3f = l21f;
s2f = s2f - s3f;
s3f = l21f;
s2f = s2f - s3f;
s3f = l24f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1f = l18f;
s2f = l19f;
s1f = s1f - s2f;
s2f = l18f;
s1f = s1f + s2f;
s2f = l19f;
s1f = s1f - s2f;
s2f = l22f;
s1f = s1f * s2f;
s2f = l20f;
s3f = l20f;
s2f = s2f + s3f;
s3f = l21f;
s2f = s2f + s3f;
s3f = l21f;
s2f = s2f + s3f;
s3f = l23f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l15f;
s3f = l14f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l24f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m150(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateX", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m151(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1f = l4f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l6f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l6f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m152(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateY", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m153(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l4f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l6f = s0f;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l6f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m154(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "rotateZ", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m155(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l4f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l6f = s0f;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l6f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m156(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m158(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m160(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "normalize", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m161(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m162(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "normalize", "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m163(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Vector3f", "z", "F", &s5a)?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
s1f = l1f;
s0f = s0f * s1f;
l3f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m164(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "cross", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m165(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "cross", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m166(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
s2f = -s2f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
s2f = -s2f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s2f = -s2f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m167(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1f = l3f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
s2f = -s2f;
s3f = l2f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1f = l1f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
s2f = -s2f;
s3f = l3f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s2f = -s2f;
s3f = l1f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l7f = s0f;
s0a = l4a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l6f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l7f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m168(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l4f = s0f;
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m169(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l1f;
s0f = s0f - s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f - s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f - s1f;
l6f = s0f;
s0f = l4f;
s1f = l4f;
s2f = l5f;
s3f = l5f;
s4f = l6f;
s5f = l6f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m170(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l4f = s0f;
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m171(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l1f;
s0f = s0f - s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f - s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f - s1f;
l6f = s0f;
s0f = l4f;
s1f = l4f;
s2f = l5f;
s3f = l5f;
s4f = l6f;
s5f = l6f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m174(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m175(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l1f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3f = l2f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5f = l3f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m176(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l4f = s0f;
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l6f = s0f;
s0f = l2f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l7f = s0f;
s0f = l7f;
s1f = l5f;
s2f = l6f;
s1f = s1f * s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
s0f = s0f / s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m177(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "angleCos", "(Lorg/joml/Vector3fc;)F", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.f();
l2f = s0f;
s0f = l2f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0f = l2f;
pc = 17; continue 'run;
}
16 => {
s0f = f32::from_bits(0x3f800000);
pc = 17; continue 'run;
}
17 => {
l2f = s0f;
s0f = l2f;
s1f = f32::from_bits(0xbf800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 30; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0f = l2f;
pc = 33; continue 'run;
}
30 => {
s0f = f32::from_bits(0xbf800000);
pc = 33; continue 'run;
}
33 => {
l2f = s0f;
s0f = l2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m19"), &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m178(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l2a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l2a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s0f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "angleSigned", "(FFFFFF)F", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m179(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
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
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5f = args.get(5).map_or(0f32, |value| value.f());
    l6f = args.get(6).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l9f = s0f;
s0f = l8f;
s1f = l3f;
s0f = s0f * s1f;
s1f = l9f;
s2f = l2f;
s1f = s1f * s2f;
s0f = s0f - s1f;
s1f = l4f;
s0f = s0f * s1f;
s1f = l9f;
s2f = l1f;
s1f = s1f * s2f;
s2f = l7f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l7f;
s2f = l2f;
s1f = s1f * s2f;
s2f = l8f;
s3f = l1f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l7f;
s2f = l1f;
s1f = s1f * s2f;
s2f = l8f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l9f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s0f), Value::F(s1f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m180(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "min", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m181(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l3f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { 1 };
if s1i >= 0 { pc = 33; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s1f = l3f;
pc = 39; continue 'run;
}
33 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
pc = 39; continue 'run;
}
39 => {
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { 1 };
if s1i >= 0 { pc = 60; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s1f = l4f;
pc = 66; continue 'run;
}
60 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
pc = 66; continue 'run;
}
66 => {
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { 1 };
if s1i >= 0 { pc = 87; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s1f = l5f;
pc = 93; continue 'run;
}
87 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
pc = 93; continue 'run;
}
93 => {
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m182(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "max", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m183(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l3f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { -1 };
if s1i <= 0 { pc = 33; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s1f = l3f;
pc = 39; continue 'run;
}
33 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
pc = 39; continue 'run;
}
39 => {
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { -1 };
if s1i <= 0 { pc = 60; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s1f = l4f;
pc = 66; continue 'run;
}
60 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
pc = 66; continue 'run;
}
66 => {
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { -1 };
if s1i <= 0 { pc = 87; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s1f = l5f;
pc = 93; continue 'run;
}
87 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
pc = 93; continue 'run;
}
93 => {
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m184(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m185(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "toString", "(Ljava/text/NumberFormat;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m12"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m186(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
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

pub fn m187(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m188(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s3a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m189(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "negate", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m190(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m191(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "absolute", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m192(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m193(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m194(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.check_cast(s0a.take(), "org/joml/Vector3f")?;
l2a = s0a.take();
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 50; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
50 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 69; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 88; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
88 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m195(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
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
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m15"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
45 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m15"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 64; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
64 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m15"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 83; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
83 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m196(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l1f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l2f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 32; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
32 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l3f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 48; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
48 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m197(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
l2f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3f = l3f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m198(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s1f = l1f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3f = l2f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Vector3f", "z", "F", &s4a)?.f();
s5f = l3f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l4f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l1f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l4f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l4f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m199(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "reflect", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m200(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s0f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "dot", "(FFF)F", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.f();
l5f = s0f;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l1f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s2f = l5f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m201(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "add", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "normalize", "()Lorg/joml/Vector3f;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m202(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "half", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m203(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "half", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m204(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "add", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "normalize", "()Lorg/joml/Vector3f;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m205(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l6f = s0f;
s0f = l2f;
s1f = l2f;
s0f = s0f * s1f;
l7f = s0f;
s0f = l7f;
s1f = l2f;
s0f = s0f * s1f;
l8f = s0f;
s0a = l3a.clone();
s1f = l4f;
s2f = l4f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l4f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l5f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l6f;
s2f = l6f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l6f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m206(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
l8f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l9f;
s1f = l4f;
s0f = s0f * s1f;
l10f = s0f;
s0a = l5a.clone();
s1f = l6f;
s2f = l6f;
s1f = s1f + s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l3a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l6f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l3a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1f = l7f;
s2f = l7f;
s1f = s1f + s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l3a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l7f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l3a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
s2a = l3a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
s2f = f32::from_bits(0x40400000);
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f * s3f;
s3f = f32::from_bits(0x40400000);
s4f = l8f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3a = l3a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l8f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m207(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "lerp", "(Lorg/joml/Vector3fc;FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m208(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
s1f = s1f - s2f;
s2f = l2f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "x", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s1f = s1f - s2f;
s2f = l2f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "y", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
s1f = s1f - s2f;
s2f = l2f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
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
let mut s0f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
33 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
38 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
return Ok(Value::F(s0f));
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

pub fn m210(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l1i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m64"), &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l1i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m64"), &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l1i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m64"), &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m211(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "z", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m212(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector3f", "z", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m213(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "get", "([FI)[F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m214(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m215(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l1f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 38; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0f = l1f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0f = l2f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
46 => {
s0i = 2i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m216(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l1f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 38; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0f = l1f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0f = l2f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
46 => {
s0i = 2i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m217(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s1f)]))?.f();
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 44; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0f = f32::from_bits(0x0);
l5f = s0f;
pc = 63; continue 'run;
}
44 => {
s0f = f32::from_bits(0x0);
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s0a.clone())])?.f();
l5f = s0f;
pc = 63; continue 'run;
}
63 => {
s0f = l3f;
s1f = l3f;
s0f = s0f * s1f;
s1f = l4f;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l5f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0a = l2a.clone();
s1f = l3f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m218(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "orthogonalize", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m219(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "orthogonalize", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m220(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "orthogonalizeUnit", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m221(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "floor", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m222(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m54"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m54"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m54"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m223(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "ceil", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m224(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m56"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m56"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m56"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m225(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "round", "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m226(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m58"), &[Value::F(s1f)]))?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "y", "F", &s1a)?.f();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m58"), &[Value::F(s1f)]))?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector3f", "z", "F", &s1a)?.f();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m58"), &[Value::F(s1f)]))?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m227(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "x", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "y", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector3f", "z", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 1i32;
pc = 35; continue 'run;
}
34 => {
s0i = 0i32;
pc = 35; continue 'run;
}
35 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m228(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    name: "org/joml/Vector3f",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Vector3fc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FFF)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3fc;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3ic;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2fc;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2ic;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()F", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()F", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "z", descriptor: "()F", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xy", descriptor: "(Lorg/joml/Vector2d;)Lorg/joml/Vector2d;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector4ic;)Lorg/joml/Vector3f;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector3f;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2fc;F)Lorg/joml/Vector3f;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2dc;F)Lorg/joml/Vector3f;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2ic;F)Lorg/joml/Vector3f;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(D)Lorg/joml/Vector3f;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DDD)Lorg/joml/Vector3f;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Vector3f;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Vector3f;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Vector3f;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Vector3f;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/FloatBuffer;)Lorg/joml/Vector3f;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/FloatBuffer;)Lorg/joml/Vector3f;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromAddress", descriptor: "(J)Lorg/joml/Vector3f;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setComponent", descriptor: "(IF)Lorg/joml/Vector3f;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getToAddress", descriptor: "(J)Lorg/joml/Vector3fc;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(FLorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulAdd", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulAdd", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulAdd", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulAdd", descriptor: "(FLorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProject", descriptor: "(Lorg/joml/Matrix4fc;FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProject", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProject", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectTranslation", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectTranslation", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectTranslation", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectTranslation", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectAffine", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectAffine", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectAffine", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectAffine", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectGeneric", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectGeneric", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectGeneric", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulProjectGeneric", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3x2fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3x2dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix3x2dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranspose", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranspose", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionTranslation", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m102 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m104 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m106 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m107 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m108 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m109 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionGeneric", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePosition", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m114 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePosition", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePositionGeneric", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m116 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePosition", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePosition", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePositionGeneric", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m119 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposePositionGeneric", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m120 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionW", descriptor: "(Lorg/joml/Matrix4fc;)F", is_static: false, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionW", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)F", is_static: false, code: Some(m122 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionW", descriptor: "(Lorg/joml/Matrix4dc;)F", is_static: false, code: Some(m123 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPositionW", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)F", is_static: false, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m126 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m127 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m128 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m129 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m130 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m131 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m132 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposeDirection", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m133 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTransposeDirection", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m134 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m135 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m136 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m137 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m138 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m139 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m140 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m141 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m142 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m146 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FFFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m147 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FFFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m148 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxisInternal", descriptor: "(FFFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m149 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m150 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m151 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m152 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m153 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m154 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m155 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "()F", is_static: false, code: Some(m156 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()F", is_static: false, code: Some(m158 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m160 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m161 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(F)Lorg/joml/Vector3f;", is_static: false, code: Some(m162 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m163 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m164 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m165 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m166 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m167 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m168 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(FFF)F", is_static: false, code: Some(m169 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m170 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(FFF)F", is_static: false, code: Some(m171 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(FFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(FFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m174 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(FFF)F", is_static: false, code: Some(m175 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angleCos", descriptor: "(Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m176 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angle", descriptor: "(Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m177 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angleSigned", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)F", is_static: false, code: Some(m178 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angleSigned", descriptor: "(FFFFFF)F", is_static: false, code: Some(m179 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m180 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m181 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m182 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m183 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m184 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m185 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: Some(m186 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m187 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m188 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m189 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m190 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m191 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m192 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m193 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m194 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Vector3fc;F)Z", is_static: false, code: Some(m195 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(FFF)Z", is_static: false, code: Some(m196 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m197 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m198 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m199 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m200 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "half", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m201 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "half", descriptor: "(FFF)Lorg/joml/Vector3f;", is_static: false, code: Some(m202 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "half", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m203 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "half", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m204 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smoothStep", descriptor: "(Lorg/joml/Vector3fc;FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m205 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hermite", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m206 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Vector3fc;F)Lorg/joml/Vector3f;", is_static: false, code: Some(m207 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Vector3fc;FLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m208 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)F", is_static: false, code: Some(m209 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILorg/joml/Vector3i;)Lorg/joml/Vector3i;", is_static: false, code: Some(m210 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m211 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m212 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: Some(m213 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: Some(m214 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxComponent", descriptor: "()I", is_static: false, code: Some(m215 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "minComponent", descriptor: "()I", is_static: false, code: Some(m216 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthogonalize", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m217 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthogonalize", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m218 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthogonalizeUnit", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m219 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthogonalizeUnit", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector3f;", is_static: false, code: Some(m220 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m221 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m222 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m223 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m224 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m225 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m226 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: Some(m227 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m228 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(12)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
