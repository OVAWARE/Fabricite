#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l2f;
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l3f = s0f;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
return Ok(Value::F(s0f));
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
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "normalize", "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "w", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "add", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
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
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "add", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "sub", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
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
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l5a.clone();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "sub", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = f64::from_bits(0x4000000000000000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s1f)]))?.f();
s1d = s1f as f64;
s0d = s0d * s1d;
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix3f", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix3d", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix3d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4d", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3f", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
l5f = s0f;
s0f = l5f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 80; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s6f = l5f;
s7f = l5f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l2f;
s1f = l6f;
s0f = s0f * s1f;
l2f = s0f;
s0f = l3f;
s1f = l6f;
s0f = s0f * s1f;
l3f = s0f;
s0f = l4f;
s1f = l6f;
s0f = s0f * s1f;
l4f = s0f;
s0f = l5f;
s1f = l6f;
s0f = s0f * s1f;
l5f = s0f;
pc = 80; continue 'run;
}
80 => {
s0a = l1a.clone();
s1f = f32::from_bits(0x40000000);
s2f = l5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m19"), &[Value::F(s2f)]))?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l6f;
s1f = f32::from_bits(0x3a83126f);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 130; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l1a.clone();
s1f = l2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 161; continue 'run;
}
130 => {
s0f = f32::from_bits(0x3f800000);
s1f = l6f;
s0f = s0f / s1f;
l6f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l6f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 161; continue 'run;
}
161 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
l5f = s0f;
s0f = l5f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 80; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s6f = l5f;
s7f = l5f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l2f;
s1f = l6f;
s0f = s0f * s1f;
l2f = s0f;
s0f = l3f;
s1f = l6f;
s0f = s0f * s1f;
l3f = s0f;
s0f = l4f;
s1f = l6f;
s0f = s0f * s1f;
l4f = s0f;
s0f = l5f;
s1f = l6f;
s0f = s0f * s1f;
l5f = s0f;
pc = 80; continue 'run;
}
80 => {
s0a = l1a.clone();
s1f = f32::from_bits(0x40000000);
s2f = l5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m19"), &[Value::F(s2f)]))?.f();
s1f = s1f * s2f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "angle", &s0a, Value::D(s1d))?;
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l6f;
s1f = f32::from_bits(0x3a83126f);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 134; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l1a.clone();
s1f = l2f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l3f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
pc = 168; continue 'run;
}
134 => {
s0f = f32::from_bits(0x3f800000);
s1f = l6f;
s0f = s0f / s1f;
l6f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l6f;
s1f = s1f * s2f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l3f;
s2f = l6f;
s1f = s1f * s2f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l6f;
s1f = s1f * s2f;
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
pc = 168; continue 'run;
}
168 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaterniond", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaterniond;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "get", "([FI)[F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "get", "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l1i;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "get", "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l1i;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
s1i = l1i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s0a = l2a.clone();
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix3f", "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix3f", "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix4f", "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix4f", "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix4x3f", "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "org/joml/MemUtil", "putMatrix4x3f", "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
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
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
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
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 2i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 3i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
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
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "w", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "setAngleAxis", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "angle", "D", &s1a)?.d();
s2a = l1a.clone();
s2d = rt.get_field("org/joml/AxisAngle4d", "x", "D", &s2a)?.d();
s3a = l1a.clone();
s3d = rt.get_field("org/joml/AxisAngle4d", "y", "D", &s3a)?.d();
s4a = l1a.clone();
s4d = rt.get_field("org/joml/AxisAngle4d", "z", "D", &s4a)?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "setAngleAxis", "(DDDD)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l1i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l5f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l5f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l5f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l5f;
s2f = l1f;
s3f = f32::from_bits(0x3f000000);
s2f = s2f * s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7d = args.get(4).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l1d;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d * s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m7"), &[Value::D(s0d)]))?.d();
l9d = s0d;
s0a = l0a.clone();
s1d = l3d;
s2d = l9d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l5d;
s2d = l9d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l7d;
s2d = l9d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l9d;
s2d = l1d;
s3d = f64::from_bits(0x3fe0000000000000);
s2d = s2d * s3d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m12"), &[Value::D(s1d), Value::D(s2d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationAxis", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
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
    l4f = args.get(4).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l5f = s0f;
s0f = l5f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l2f;
s1f = l2f;
s0f = s0f * s1f;
s1f = l3f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l4f;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l7f;
s1f = s1f * s2f;
s2f = l6f;
s1f = s1f * s2f;
s2f = l3f;
s3f = l7f;
s2f = s2f * s3f;
s3f = l6f;
s2f = s2f * s3f;
s3f = l4f;
s4f = l7f;
s3f = s3f * s4f;
s4f = l6f;
s3f = s3f * s4f;
s4f = l6f;
s5f = l5f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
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
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationAxis", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l2f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l3f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0x0);
s4f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l2f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l3f = s0f;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s2f = l2f;
s3f = f32::from_bits(0x0);
s4f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l2f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l3f = s0f;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s2f = f32::from_bits(0x0);
s3f = l2f;
s4f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5f = args.get(5).map_or(0f32, |value| value.f());
    l6f = args.get(6).map_or(0f32, |value| value.f());
    l7f = args.get(7).map_or(0f32, |value| value.f());
    l8f = args.get(8).map_or(0f32, |value| value.f());
    l9f = args.get(9).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
l10f = s0f;
s0f = l2f;
l11f = s0f;
s0f = l3f;
l12f = s0f;
s0f = l4f;
l13f = s0f;
s0f = l5f;
l14f = s0f;
s0f = l6f;
l15f = s0f;
s0f = l7f;
l16f = s0f;
s0f = l8f;
l17f = s0f;
s0f = l9f;
l18f = s0f;
s0f = l1f;
s1f = l1f;
s0f = s0f * s1f;
s1f = l2f;
s2f = l2f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l3f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l19f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l6f;
s2f = l6f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l20f = s0f;
s0f = l7f;
s1f = l7f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l8f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l9f;
s2f = l9f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l21f = s0f;
s0f = l10f;
s1f = l19f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l11f;
s1f = l19f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l12f;
s1f = l19f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l13f;
s1f = l20f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l14f;
s1f = l20f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l15f;
s1f = l20f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l16f;
s1f = l21f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l17f;
s1f = l21f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l18f;
s1f = l21f;
s0f = s0f * s1f;
l18f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = l11f;
s3f = l12f;
s4f = l13f;
s5f = l14f;
s6f = l15f;
s7f = l16f;
s8f = l17f;
s9f = l18f;
rt.enter(crate::m10_library_joml::c45::m71, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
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
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5f = args.get(5).map_or(0f32, |value| value.f());
    l6f = args.get(6).map_or(0f32, |value| value.f());
    l7f = args.get(7).map_or(0f32, |value| value.f());
    l8f = args.get(8).map_or(0f32, |value| value.f());
    l9f = args.get(9).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = l5f;
s0f = s0f + s1f;
s1f = l9f;
s0f = s0f + s1f;
l11f = s0f;
s0f = l11f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 78; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0f = l11f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l10f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f000000);
s1f = l10f;
s0f = s0f / s1f;
l10f = s0f;
s0a = l0a.clone();
s1f = l6f;
s2f = l8f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l7f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
pc = 298; continue 'run;
}
78 => {
s0f = l1f;
s1f = l5f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 159; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0f = l1f;
s1f = l9f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 159; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0f = l1f;
s1f = l5f;
s2f = l9f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l10f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f000000);
s1f = l10f;
s0f = s0f / s1f;
l10f = s0f;
s0a = l0a.clone();
s1f = l4f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l6f;
s2f = l8f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 298; continue 'run;
}
159 => {
s0f = l5f;
s1f = l9f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 234; continue 'run; }
pc = 167; continue 'run;
}
167 => {
s0f = l5f;
s1f = l9f;
s2f = l1f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l10f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f000000);
s1f = l10f;
s0f = s0f / s1f;
l10f = s0f;
s0a = l0a.clone();
s1f = l8f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l7f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 298; continue 'run;
}
234 => {
s0f = l9f;
s1f = l1f;
s2f = l5f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l10f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f000000);
s1f = l10f;
s0f = s0f / s1f;
l10f = s0f;
s0a = l0a.clone();
s1f = l3f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l8f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 298; continue 'run;
}
298 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11d: f64 = 0f64;
let mut l13d: f64 = 0f64;
let mut l15d: f64 = 0f64;
let mut l17d: f64 = 0f64;
let mut l19d: f64 = 0f64;
let mut l1d: f64 = 0f64;
let mut l21d: f64 = 0f64;
let mut l23d: f64 = 0f64;
let mut l25d: f64 = 0f64;
let mut l27d: f64 = 0f64;
let mut l29d: f64 = 0f64;
let mut l31d: f64 = 0f64;
let mut l33d: f64 = 0f64;
let mut l35d: f64 = 0f64;
let mut l37d: f64 = 0f64;
let mut l39d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l41d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1d: f64 = 0f64;
let mut s2d: f64 = 0f64;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut s5d: f64 = 0f64;
let mut s6d: f64 = 0f64;
let mut s7d: f64 = 0f64;
let mut s8d: f64 = 0f64;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7d = args.get(4).map_or(0f64, |value| value.d());
    l9d = args.get(5).map_or(0f64, |value| value.d());
    l11d = args.get(6).map_or(0f64, |value| value.d());
    l13d = args.get(7).map_or(0f64, |value| value.d());
    l15d = args.get(8).map_or(0f64, |value| value.d());
    l17d = args.get(9).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l1d;
l19d = s0d;
s0d = l3d;
l21d = s0d;
s0d = l5d;
l23d = s0d;
s0d = l7d;
l25d = s0d;
s0d = l9d;
l27d = s0d;
s0d = l11d;
l29d = s0d;
s0d = l13d;
l31d = s0d;
s0d = l15d;
l33d = s0d;
s0d = l17d;
l35d = s0d;
s0d = l1d;
s1d = l1d;
s0d = s0d * s1d;
s1d = l3d;
s2d = l3d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l5d;
s2d = l5d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l37d = s0d;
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
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l39d = s0d;
s0d = l13d;
s1d = l13d;
s0d = s0d * s1d;
s1d = l15d;
s2d = l15d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l17d;
s2d = l17d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l41d = s0d;
s0d = l19d;
s1d = l37d;
s0d = s0d * s1d;
l19d = s0d;
s0d = l21d;
s1d = l37d;
s0d = s0d * s1d;
l21d = s0d;
s0d = l23d;
s1d = l37d;
s0d = s0d * s1d;
l23d = s0d;
s0d = l25d;
s1d = l39d;
s0d = s0d * s1d;
l25d = s0d;
s0d = l27d;
s1d = l39d;
s0d = s0d * s1d;
l27d = s0d;
s0d = l29d;
s1d = l39d;
s0d = s0d * s1d;
l29d = s0d;
s0d = l31d;
s1d = l41d;
s0d = s0d * s1d;
l31d = s0d;
s0d = l33d;
s1d = l41d;
s0d = s0d * s1d;
l33d = s0d;
s0d = l35d;
s1d = l41d;
s0d = s0d * s1d;
l35d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = l21d;
s3d = l23d;
s4d = l25d;
s5d = l27d;
s6d = l29d;
s7d = l31d;
s8d = l33d;
s9d = l35d;
rt.enter(crate::m10_library_joml::c45::m73, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11d: f64 = 0f64;
let mut l13d: f64 = 0f64;
let mut l15d: f64 = 0f64;
let mut l17d: f64 = 0f64;
let mut l19d: f64 = 0f64;
let mut l1d: f64 = 0f64;
let mut l21d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7d = args.get(4).map_or(0f64, |value| value.d());
    l9d = args.get(5).map_or(0f64, |value| value.d());
    l11d = args.get(6).map_or(0f64, |value| value.d());
    l13d = args.get(7).map_or(0f64, |value| value.d());
    l15d = args.get(8).map_or(0f64, |value| value.d());
    l17d = args.get(9).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l1d;
s1d = l9d;
s0d = s0d + s1d;
s1d = l17d;
s0d = s0d + s1d;
l21d = s0d;
s0d = l21d;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 85; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0d = l21d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0d = f64::from_bits(0x3fe0000000000000);
s1d = l19d;
s0d = s0d / s1d;
l19d = s0d;
s0a = l0a.clone();
s1d = l11d;
s2d = l15d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l13d;
s2d = l5d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l3d;
s2d = l7d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
pc = 326; continue 'run;
}
85 => {
s0d = l1d;
s1d = l9d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 173; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0d = l1d;
s1d = l17d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 173; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0d = l1d;
s1d = l9d;
s2d = l17d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0d = f64::from_bits(0x3fe0000000000000);
s1d = l19d;
s0d = s0d / s1d;
l19d = s0d;
s0a = l0a.clone();
s1d = l7d;
s2d = l3d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l5d;
s2d = l13d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l11d;
s2d = l15d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 326; continue 'run;
}
173 => {
s0d = l9d;
s1d = l17d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 255; continue 'run; }
pc = 181; continue 'run;
}
181 => {
s0d = l9d;
s1d = l17d;
s2d = l1d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0d = f64::from_bits(0x3fe0000000000000);
s1d = l19d;
s0d = s0d / s1d;
l19d = s0d;
s0a = l0a.clone();
s1d = l15d;
s2d = l11d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l7d;
s2d = l3d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l13d;
s2d = l5d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 326; continue 'run;
}
255 => {
s0d = l17d;
s1d = l1d;
s2d = l9d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0d = f64::from_bits(0x3fe0000000000000);
s1d = l19d;
s0d = s0d / s1d;
l19d = s0d;
s0a = l0a.clone();
s1d = l5d;
s2d = l13d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l15d;
s2d = l11d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l3d;
s2d = l7d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 326; continue 'run;
}
326 => {
return Ok(Value::Void);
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m70, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m70, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m72, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m71, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m71, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix4x3dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m73, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m72, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m73, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m70, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
rt.enter(crate::m10_library_joml::c45::m71, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::F(s7f), Value::F(s8f), Value::F(s9f)])?;
s0a = l0a.clone();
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
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m72, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s4a.clone())])?.d();
s5a = l1a.clone();
s5d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l1a.clone();
s6d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s6a.clone())])?.d();
s7a = l1a.clone();
s7d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l1a.clone();
s8d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s8a.clone())])?.d();
s9a = l1a.clone();
s9d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s9a.clone())])?.d();
rt.enter(crate::m10_library_joml::c45::m73, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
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
s4f = l2f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "fromAxisAngleRad", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l4f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l5f = s0f;
s0f = l5f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l1f;
s2f = l1f;
s1f = s1f * s2f;
s2f = l2f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l3f;
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
s0f = s0f / s1f;
l7f = s0f;
s0f = l7f;
s1f = l6f;
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s1f = l1f;
s2f = l8f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
s2f = l8f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l8f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l6f;
s2f = l5f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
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
s4f = l2f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m49"), &[Value::F(s4f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "fromAxisAngleRad", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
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
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m49"), &[Value::F(s4f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "fromAxisAngleRad", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "mul", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11a: Ref = None;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s8a.clone())])?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s9a.clone())])?.f();
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10a = l1a.clone();
s10f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s10a.clone())])?.f();
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s9a.clone())])?.f();
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11a = l1a.clone();
s11f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s11a.clone())])?.f();
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "mul", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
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
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l1f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l3f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l2f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l2f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l3f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l4f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l1f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l3f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l2f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l1f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l4f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l4f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l1f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l2f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l3f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "mul", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "premul", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11a: Ref = None;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s7a.clone())])?.f();
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s4a.clone())])?.f();
s4f = -s4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s8a.clone())])?.f();
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "x", "F", &s9a)?.f();
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s7a.clone())])?.f();
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "x", "F", &s8a)?.f();
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s9a.clone())])?.f();
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "w", "F", &s10a)?.f();
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s6a.clone())])?.f();
s6f = -s6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "x", "F", &s7a)?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s8a.clone())])?.f();
s8f = -s8f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "y", "F", &s9a)?.f();
s10a = l1a.clone();
s10f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s10a.clone())])?.f();
s10f = -s10f;
s11a = l0a.clone();
s11f = rt.get_field("org/joml/Quaternionf", "z", "F", &s11a)?.f();
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "premul", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11a: Ref = None;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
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
s0a = l5a.clone();
s1f = l4f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3f = l1f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l2f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7f = l3f;
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l4f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4f = l1f;
s4f = -s4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6f = l2f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8f = l3f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "x", "F", &s9a)?.f();
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = l4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5f = l1f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l2f;
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "x", "F", &s8a)?.f();
s9f = l3f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "w", "F", &s10a)?.f();
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4f = l4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s6f = l1f;
s6f = -s6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "x", "F", &s7a)?.f();
s8f = l2f;
s8f = -s8f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "y", "F", &s9a)?.f();
s10f = l3f;
s10f = -s10f;
s11a = l0a.clone();
s11f = rt.get_field("org/joml/Quaternionf", "z", "F", &s11a)?.f();
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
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
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m102(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m104(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l4f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l2f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m106(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l6f;
s1f = -s1f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m107(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l6f;
s1f = -s1f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m108(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m109(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l9f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l9f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l8f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l15f = s0f;
s0a = l4a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l15f;
s1f = s1f * s2f;
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l13f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l15f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l15f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l13f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l15f;
s2f = s2f * s3f;
s3f = l1f;
s4f = l6f;
s5f = l5f;
s4f = s4f - s5f;
s5f = l7f;
s4f = s4f - s5f;
s5f = l8f;
s4f = s4f + s5f;
s5f = l15f;
s4f = s4f * s5f;
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l11f;
s8f = l12f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l15f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l15f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l11f;
s7f = l12f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l15f;
s5f = s5f * s6f;
s6f = l2f;
s7f = l7f;
s8f = l5f;
s7f = s7f - s8f;
s8f = l6f;
s7f = s7f - s8f;
s8f = l8f;
s7f = s7f + s8f;
s8f = l15f;
s7f = s7f * s8f;
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m119(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "w", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l6f;
s1f = l6f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l7f;
s1f = l7f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l8f;
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l6f;
s1f = l7f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l6f;
s1f = l8f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l7f;
s1f = l8f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l19f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l10f;
s2f = l11f;
s1f = s1f + s2f;
s2f = l12f;
s1f = s1f + s2f;
s2f = l13f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l20f = s0f;
s0a = l4a.clone();
s1f = l10f;
s2f = l11f;
s1f = s1f - s2f;
s2f = l12f;
s1f = s1f - s2f;
s2f = l13f;
s1f = s1f + s2f;
s2f = l20f;
s1f = s1f * s2f;
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l14f;
s5f = l18f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l20f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l15f;
s7f = l19f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l20f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l14f;
s4f = l18f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l20f;
s2f = s2f * s3f;
s3f = l1f;
s4f = l11f;
s5f = l10f;
s4f = s4f - s5f;
s5f = l12f;
s4f = s4f - s5f;
s5f = l13f;
s4f = s4f + s5f;
s5f = l20f;
s4f = s4f * s5f;
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l16f;
s8f = l17f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l20f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l15f;
s5f = l19f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l20f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l16f;
s7f = l17f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l20f;
s5f = s5f * s6f;
s6f = l2f;
s7f = l12f;
s8f = l10f;
s7f = s7f - s8f;
s8f = l11f;
s7f = s7f - s8f;
s8f = l13f;
s7f = s7f + s8f;
s8f = l20f;
s7f = s7f * s8f;
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m120(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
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
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector3f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m122(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m123(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l4a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l9f;
s3f = l12f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l6f;
s5f = l13f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l7f;
s7f = l11f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l6f;
s4f = l13f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l1f;
s4f = f32::from_bits(0xc0000000);
s5f = l5f;
s6f = l12f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l10f;
s8f = l8f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l7f;
s5f = l11f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l8f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l2f;
s7f = f32::from_bits(0xc0000000);
s8f = l5f;
s9f = l9f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l4a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l9f;
s3f = l12f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l6f;
s5f = l13f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l7f;
s7f = l11f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l6f;
s4f = l13f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l1f;
s4f = f32::from_bits(0xc0000000);
s5f = l5f;
s6f = l12f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l10f;
s8f = l8f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l7f;
s5f = l11f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l8f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l2f;
s7f = f32::from_bits(0xc0000000);
s8f = l5f;
s9f = l9f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m126(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m127(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m128(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l8f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l15f = s0f;
s0a = l4a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l15f;
s1f = s1f * s2f;
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l13f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l15f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l15f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l13f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l15f;
s2f = s2f * s3f;
s3f = l1f;
s4f = l6f;
s5f = l5f;
s4f = s4f - s5f;
s5f = l7f;
s4f = s4f - s5f;
s5f = l8f;
s4f = s4f + s5f;
s5f = l15f;
s4f = s4f * s5f;
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l11f;
s8f = l12f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l15f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l15f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l11f;
s7f = l12f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l15f;
s5f = s5f * s6f;
s6f = l2f;
s7f = l7f;
s8f = l5f;
s7f = s7f - s8f;
s8f = l6f;
s7f = s7f - s8f;
s8f = l8f;
s7f = s7f + s8f;
s8f = l15f;
s7f = s7f * s8f;
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m129(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "w", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l5f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l6f;
s1f = l6f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l7f;
s1f = l7f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l8f;
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l6f;
s1f = l7f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l6f;
s1f = l8f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l7f;
s1f = l8f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l19f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l10f;
s2f = l11f;
s1f = s1f + s2f;
s2f = l12f;
s1f = s1f + s2f;
s2f = l13f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l20f = s0f;
s0a = l4a.clone();
s1f = l10f;
s2f = l11f;
s1f = s1f - s2f;
s2f = l12f;
s1f = s1f - s2f;
s2f = l13f;
s1f = s1f + s2f;
s2f = l20f;
s1f = s1f * s2f;
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l14f;
s5f = l18f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l20f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l15f;
s7f = l19f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l20f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l14f;
s4f = l18f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l20f;
s2f = s2f * s3f;
s3f = l1f;
s4f = l11f;
s5f = l10f;
s4f = s4f - s5f;
s5f = l12f;
s4f = s4f - s5f;
s5f = l13f;
s4f = s4f + s5f;
s5f = l20f;
s4f = s4f * s5f;
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l16f;
s8f = l17f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l20f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l15f;
s5f = l19f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l20f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l16f;
s7f = l17f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l20f;
s5f = s5f * s6f;
s6f = l2f;
s7f = l12f;
s8f = l10f;
s7f = s7f - s8f;
s8f = l11f;
s7f = s7f - s8f;
s8f = l13f;
s7f = s7f + s8f;
s8f = l20f;
s7f = s7f * s8f;
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m130(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/Vector3d", "x", "D", &s1a)?.d();
s2a = l1a.clone();
s2d = rt.get_field("org/joml/Vector3d", "y", "D", &s2a)?.d();
s3a = l1a.clone();
s3d = rt.get_field("org/joml/Vector3d", "z", "D", &s3a)?.d();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m131(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/Vector3d", "x", "D", &s1a)?.d();
s2a = l1a.clone();
s2d = rt.get_field("org/joml/Vector3d", "y", "D", &s2a)?.d();
s3a = l1a.clone();
s3d = rt.get_field("org/joml/Vector3d", "z", "D", &s3a)?.d();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m132(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector4f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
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
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.get_field("org/joml/Vector4f", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m135(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m136(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l4a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l9f;
s3f = l12f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l6f;
s5f = l13f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l7f;
s7f = l11f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l6f;
s4f = l13f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l1f;
s4f = f32::from_bits(0xc0000000);
s5f = l5f;
s6f = l12f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l10f;
s8f = l8f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l7f;
s5f = l11f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l8f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l2f;
s7f = f32::from_bits(0xc0000000);
s8f = l5f;
s9f = l9f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m137(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l4a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l9f;
s3f = l12f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l1f;
s3f = f32::from_bits(0x40000000);
s4f = l6f;
s5f = l13f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l2f;
s5f = f32::from_bits(0x40000000);
s6f = l7f;
s7f = l11f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l3f;
s5f = s5f * s6f;
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = f32::from_bits(0x40000000);
s3f = l6f;
s4f = l13f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l1f;
s4f = f32::from_bits(0xc0000000);
s5f = l5f;
s6f = l12f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s5f = l2f;
s6f = f32::from_bits(0x40000000);
s7f = l10f;
s8f = l8f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l3f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = f32::from_bits(0x40000000);
s4f = l7f;
s5f = l11f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l1f;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l8f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l2f;
s7f = f32::from_bits(0xc0000000);
s8f = l5f;
s9f = l9f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s8f = l3f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m138(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m139(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l2f;
s2f = l3f;
s1f = s1f + s2f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m140(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m141(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m142(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l6f;
s1f = -s1f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l6f;
s1f = -s1f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f - s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m146(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l9f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m147(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l7f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l8f;
s2f = l8f;
s1f = s1f + s2f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l9f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m148(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector4d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m149(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s1f = l4f;
s2f = l7f;
s1f = s1f + s2f;
s2f = l4f;
s1f = s1f + s2f;
s2f = l7f;
s1f = s1f + s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = l5f;
s2f = l5f;
s1f = s1f + s2f;
s2f = l6f;
s1f = s1f - s2f;
s2f = l6f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s2f = l2f;
s1f = s1f - s2f;
s2f = l2f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f - s2f;
s1d = s1f as f64;
rt.put_field("org/joml/Vector3d", "z", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m150(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m151(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m152(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m153(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m154(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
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
s1d = s1f as f64;
s2f = l2f;
s2d = s2f as f64;
s3f = l3f;
s3d = s3f as f64;
s4a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m155(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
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
s1d = s1f as f64;
s2f = l2f;
s2d = s2f as f64;
s3f = l3f;
s3d = s3f as f64;
s4a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m156(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l17f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l8f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f + s2f;
s2f = l11f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l18f = s0f;
s0a = l7a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f - s2f;
s2f = l11f;
s1f = s1f + s2f;
s2f = l18f;
s1f = s1f * s2f;
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l12f;
s5f = l16f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l18f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l17f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l18f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l12f;
s4f = l16f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l18f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = l9f;
s5f = l8f;
s4f = s4f - s5f;
s5f = l10f;
s4f = s4f - s5f;
s5f = l11f;
s4f = s4f + s5f;
s5f = l18f;
s4f = s4f * s5f;
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l14f;
s8f = l15f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l18f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l13f;
s5f = l17f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l18f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l14f;
s7f = l15f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l18f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = l10f;
s8f = l8f;
s7f = s7f - s8f;
s8f = l9f;
s7f = s7f - s8f;
s8f = l11f;
s7f = s7f + s8f;
s8f = l18f;
s7f = s7f * s8f;
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3d", "set", "(DDD)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m157(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1d: f64 = 0f64;
let mut l20f: f32 = 0f32;
let mut l21f: f32 = 0f32;
let mut l22f: f32 = 0f32;
let mut l23f: f32 = 0f32;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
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
let mut s7f: f32 = 0f32;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "w", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l10f;
s1f = l10f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l11f;
s1f = l11f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l12f;
s1f = l12f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l9f;
s1f = l10f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l9f;
s1f = l11f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l10f;
s1f = l11f;
s0f = s0f * s1f;
l19f = s0f;
s0f = l9f;
s1f = l12f;
s0f = s0f * s1f;
l20f = s0f;
s0f = l11f;
s1f = l12f;
s0f = s0f * s1f;
l21f = s0f;
s0f = l10f;
s1f = l12f;
s0f = s0f * s1f;
l22f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l13f;
s2f = l14f;
s1f = s1f + s2f;
s2f = l15f;
s1f = s1f + s2f;
s2f = l16f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l23f = s0f;
s0a = l7a.clone();
s1f = l13f;
s2f = l14f;
s1f = s1f - s2f;
s2f = l15f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f + s2f;
s2f = l23f;
s1f = s1f * s2f;
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l17f;
s5f = l21f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l23f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l18f;
s7f = l22f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l23f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l17f;
s4f = l21f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l23f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = l14f;
s5f = l13f;
s4f = s4f - s5f;
s5f = l15f;
s4f = s4f - s5f;
s5f = l16f;
s4f = s4f + s5f;
s5f = l23f;
s4f = s4f * s5f;
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l19f;
s8f = l20f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l23f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l18f;
s5f = l22f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l23f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l19f;
s7f = l20f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l23f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = l15f;
s8f = l13f;
s7f = s7f - s8f;
s8f = l14f;
s7f = s7f - s8f;
s8f = l16f;
s7f = s7f + s8f;
s8f = l23f;
s7f = s7f * s8f;
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3d", "set", "(DDD)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m158(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transform", "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m159(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverse", "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m160(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l17f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l8f;
s2f = l9f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f + s2f;
s2f = l11f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l18f = s0f;
s0a = l7a.clone();
s1f = l8f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l10f;
s1f = s1f - s2f;
s2f = l11f;
s1f = s1f + s2f;
s2f = l18f;
s1f = s1f * s2f;
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l12f;
s5f = l16f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l18f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l17f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l18f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l12f;
s4f = l16f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s3f = l18f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = l9f;
s5f = l8f;
s4f = s4f - s5f;
s5f = l10f;
s4f = s4f - s5f;
s5f = l11f;
s4f = s4f + s5f;
s5f = l18f;
s4f = s4f * s5f;
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l14f;
s8f = l15f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s7f = l18f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l13f;
s5f = l17f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s4f = l18f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l14f;
s7f = l15f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s6f = l18f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = l10f;
s8f = l8f;
s7f = s7f - s8f;
s8f = l9f;
s7f = s7f - s8f;
s8f = l11f;
s7f = s7f + s8f;
s8f = l18f;
s7f = s7f * s8f;
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4d", "set", "(DDD)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m161(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1d: f64 = 0f64;
let mut l20f: f32 = 0f32;
let mut l21f: f32 = 0f32;
let mut l22f: f32 = 0f32;
let mut l23f: f32 = 0f32;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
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
let mut s7f: f32 = 0f32;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "w", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l10f;
s1f = l10f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l11f;
s1f = l11f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l12f;
s1f = l12f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l9f;
s1f = l10f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l9f;
s1f = l11f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l10f;
s1f = l11f;
s0f = s0f * s1f;
l19f = s0f;
s0f = l9f;
s1f = l12f;
s0f = s0f * s1f;
l20f = s0f;
s0f = l11f;
s1f = l12f;
s0f = s0f * s1f;
l21f = s0f;
s0f = l10f;
s1f = l12f;
s0f = s0f * s1f;
l22f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l13f;
s2f = l14f;
s1f = s1f + s2f;
s2f = l15f;
s1f = s1f + s2f;
s2f = l16f;
s1f = s1f + s2f;
s0f = s0f / s1f;
l23f = s0f;
s0a = l7a.clone();
s1f = l13f;
s2f = l14f;
s1f = s1f - s2f;
s2f = l15f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f + s2f;
s2f = l23f;
s1f = s1f * s2f;
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l17f;
s5f = l21f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l23f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l18f;
s7f = l22f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l23f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l17f;
s4f = l21f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s3f = l23f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = l14f;
s5f = l13f;
s4f = s4f - s5f;
s5f = l15f;
s4f = s4f - s5f;
s5f = l16f;
s4f = s4f + s5f;
s5f = l23f;
s4f = s4f * s5f;
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l19f;
s8f = l20f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s7f = l23f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l18f;
s5f = l22f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s4f = l23f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l19f;
s7f = l20f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s6f = l23f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = l15f;
s8f = l13f;
s7f = s7f - s8f;
s8f = l14f;
s7f = s7f - s8f;
s8f = l16f;
s7f = s7f + s8f;
s8f = l23f;
s7f = s7f * s8f;
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4d", "set", "(DDD)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m162(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m163(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m164(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m165(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m166(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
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
s1d = s1f as f64;
s2f = l2f;
s2d = s2f as f64;
s3f = l3f;
s3d = s3f as f64;
s4a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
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
s1d = s1f as f64;
s2f = l2f;
s2d = s2f as f64;
s3f = l3f;
s3d = s3f as f64;
s4a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m168(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l7a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l12f;
s3f = l15f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l16f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l16f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = f32::from_bits(0xc0000000);
s5f = l8f;
s6f = l15f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l13f;
s8f = l11f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l11f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = f32::from_bits(0xc0000000);
s8f = l8f;
s9f = l12f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3d", "set", "(DDD)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m169(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l7a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l12f;
s3f = l15f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l16f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l16f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = f32::from_bits(0xc0000000);
s5f = l8f;
s6f = l15f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l13f;
s8f = l11f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l11f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = f32::from_bits(0xc0000000);
s8f = l8f;
s9f = l12f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3d", "set", "(DDD)Lorg/joml/Vector3d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m170(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformUnit", "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m171(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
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
s1d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "y", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Interface, "org/joml/Vector4dc", "z", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "transformInverseUnit", "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m172(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l7a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l12f;
s3f = l15f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l16f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l16f;
s3f = s3f + s4f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = f32::from_bits(0xc0000000);
s5f = l8f;
s6f = l15f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l13f;
s8f = l11f;
s7f = s7f - s8f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f - s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l11f;
s6f = s6f + s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = f32::from_bits(0xc0000000);
s8f = l8f;
s9f = l12f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4d", "set", "(DDD)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m173(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
let mut s3f: f32 = 0f32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s7d: f64 = 0f64;
let mut s7f: f32 = 0f32;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
    l7a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l15f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l16f = s0f;
s0a = l7a.clone();
s1f = f32::from_bits(0xc0000000);
s2f = l12f;
s3f = l15f;
s2f = s2f + s3f;
s3f = f32::from_bits(0x3f800000);
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s1d = s1f as f64;
s2d = l1d;
s3f = f32::from_bits(0x40000000);
s4f = l9f;
s5f = l16f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l3d;
s5f = f32::from_bits(0x40000000);
s6f = l10f;
s7f = l14f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l5d;
s5d = s5d * s6d;
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s1d), Value::D(s2d), Value::D(s3d)]))?.d();
s2f = f32::from_bits(0x40000000);
s3f = l9f;
s4f = l16f;
s3f = s3f - s4f;
s2f = s2f * s3f;
s2d = s2f as f64;
s3d = l1d;
s4f = f32::from_bits(0xc0000000);
s5f = l8f;
s6f = l15f;
s5f = s5f + s6f;
s6f = f32::from_bits(0x3f800000);
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s4d = s4f as f64;
s5d = l3d;
s6f = f32::from_bits(0x40000000);
s7f = l13f;
s8f = l11f;
s7f = s7f + s8f;
s6f = s6f * s7f;
s6d = s6f as f64;
s7d = l5d;
s6d = s6d * s7d;
s4d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s4d), Value::D(s5d), Value::D(s6d)]))?.d();
s2d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s2d), Value::D(s3d), Value::D(s4d)]))?.d();
s3f = f32::from_bits(0x40000000);
s4f = l10f;
s5f = l14f;
s4f = s4f + s5f;
s3f = s3f * s4f;
s3d = s3f as f64;
s4d = l1d;
s5f = f32::from_bits(0x40000000);
s6f = l13f;
s7f = l11f;
s6f = s6f - s7f;
s5f = s5f * s6f;
s5d = s5f as f64;
s6d = l3d;
s7f = f32::from_bits(0xc0000000);
s8f = l8f;
s9f = l12f;
s8f = s8f + s9f;
s9f = f32::from_bits(0x3f800000);
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s7d = s7f as f64;
s8d = l5d;
s7d = s7d * s8d;
s5d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s5d), Value::D(s6d), Value::D(s7d)]))?.d();
s3d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m63"), &[Value::D(s3d), Value::D(s4d), Value::D(s5d)]))?.d();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4d", "set", "(DDD)Lorg/joml/Vector4d;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m174(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
let mut s7f: f32 = 0f32;
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "w", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l2f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m175(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "invert", "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m176(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s7a.clone())])?.f();
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s8a.clone())])?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s0f = s0f / s1f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1f = l3f;
s0f = s0f * s1f;
l7f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l4f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l7f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l5f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l5f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l6f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l4f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l6f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l5f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l4f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l7f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l7f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l4f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l5f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l6f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m177(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "div", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m178(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m179(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "div", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m180(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "conjugate", "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m181(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m182(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m183(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateXYZ", "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m184(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l5f = s0f;
s0f = l5f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l6f = s0f;
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l7f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l8f = s0f;
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l9f = s0f;
s0f = l9f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l10f = s0f;
s0f = l8f;
s1f = l10f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l10f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l6f;
s1f = l11f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l15f = s0f;
s0f = l5f;
s1f = l11f;
s0f = s0f * s1f;
s1f = l6f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l16f = s0f;
s0f = l6f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l17f = s0f;
s0f = l6f;
s1f = l14f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l18f = s0f;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l16f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l15f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l18f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l17f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l17f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l18f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l15f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l16f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l18f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l17f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l16f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l15f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l15f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l16f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l17f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l18f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m185(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateZYX", "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m186(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l5f = s0f;
s0f = l5f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l6f = s0f;
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l7f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l8f = s0f;
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l9f = s0f;
s0f = l9f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l10f = s0f;
s0f = l8f;
s1f = l10f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l10f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l6f;
s1f = l11f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l15f = s0f;
s0f = l5f;
s1f = l11f;
s0f = s0f * s1f;
s1f = l6f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l16f = s0f;
s0f = l6f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l17f = s0f;
s0f = l6f;
s1f = l14f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l18f = s0f;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l16f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l15f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l18f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l17f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l17f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l18f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l15f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l16f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l18f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l17f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l16f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l15f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l15f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l16f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l17f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l18f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m187(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateYXZ", "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m188(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l5f = s0f;
s0f = l5f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l6f = s0f;
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l7f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l8f = s0f;
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l9f = s0f;
s0f = l9f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l10f = s0f;
s0f = l8f;
s1f = l5f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l7f;
s1f = l6f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l5f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l8f;
s1f = l6f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l11f;
s1f = l10f;
s0f = s0f * s1f;
s1f = l12f;
s2f = l9f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l15f = s0f;
s0f = l12f;
s1f = l10f;
s0f = s0f * s1f;
s1f = l11f;
s2f = l9f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l16f = s0f;
s0f = l14f;
s1f = l9f;
s0f = s0f * s1f;
s1f = l13f;
s2f = l10f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l17f = s0f;
s0f = l14f;
s1f = l10f;
s0f = s0f * s1f;
s1f = l13f;
s2f = l9f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l18f = s0f;
s0a = l4a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l15f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l18f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l17f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l16f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l16f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l17f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l18f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l15f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l17f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l16f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l15f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l18f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l18f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l15f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l16f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l17f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m189(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0x40000000);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f + s3f;
s1f = s1f * s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m29"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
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
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = f32::from_bits(0xc0000000);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m29"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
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
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1f = f32::from_bits(0x40000000);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f + s3f;
s1f = s1f * s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m29"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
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
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1f = f32::from_bits(0xc0000000);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m29"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f000000);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s1f), Value::F(s2f)]))?.f();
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "w", "F", &s6a)?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m194(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l6f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l7f = s0f;
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l8f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l9f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l6f;
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l8f;
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s1f = l5f;
s2f = l10f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l11f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
s2f = l10f;
s1f = s1f * s2f;
s2f = l5f;
s3f = l11f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l5f;
s2f = l12f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l13f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l5f;
s2f = l13f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l12f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m195(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l6f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l7f = s0f;
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l8f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l9f = s0f;
s0f = l7f;
s1f = l9f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l6f;
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l8f;
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s1f = l5f;
s2f = l10f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l11f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
s2f = l10f;
s1f = s1f * s2f;
s2f = l5f;
s3f = l11f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l5f;
s2f = l12f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l13f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l5f;
s2f = l13f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l12f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m196(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l2f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l2f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l6f = s0f;
s0f = l6f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l7f = s0f;
s0f = l3f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l8f;
s1f = l3f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l9f = s0f;
s0f = l7f;
s1f = l4f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l6f;
s1f = l5f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l6f;
s1f = l4f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l7f;
s1f = l5f;
s0f = s0f * s1f;
l13f = s0f;
s0a = l0a.clone();
s1f = l10f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l11f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l11f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l10f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l13f;
s2f = l8f;
s1f = s1f * s2f;
s2f = l12f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l13f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l12f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m197(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "slerp", "(Lorg/joml/Quaternionfc;FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m198(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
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
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "w", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s7a.clone())])?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l4f = s0f;
s0f = l4f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l5f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x358637bd);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 127; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0f = f32::from_bits(0x3f800000);
s1f = l5f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l8f = s0f;
s0f = l8f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l9f = s0f;
s0f = l8f;
s1f = l9f;
s0f = s0f * s1f;
s1f = l5f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m25"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l10f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l2f;
s0f = s0f - s1f;
s1f = l10f;
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
s1f = l9f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l2f;
s1f = l10f;
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
s1f = l9f;
s0f = s0f * s1f;
l7f = s0f;
pc = 135; continue 'run;
}
127 => {
s0f = f32::from_bits(0x3f800000);
s1f = l2f;
s0f = s0f - s1f;
l6f = s0f;
s0f = l2f;
l7f = s0f;
pc = 135; continue 'run;
}
135 => {
s0f = l4f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 147; continue 'run; }
pc = 142; continue 'run;
}
142 => {
s0f = l7f;
pc = 150; continue 'run;
}
147 => {
s0f = l7f;
s0f = -s0f;
pc = 150; continue 'run;
}
150 => {
l7f = s0f;
s0a = l3a.clone();
s1f = l6f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3f = l7f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l6f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l7f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l6f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s3f = l7f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l6f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l7f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m200(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "scale", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m201(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0a = l2a.clone();
s1f = l3f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l3f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l3f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l3f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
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
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m203(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "integrate", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m204(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15f: f32 = 0f32;
let mut l16f: f32 = 0f32;
let mut l1f: f32 = 0f32;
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
let mut s0i: i32 = 0i32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11a: Ref = None;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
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
s1f = l2f;
s0f = s0f * s1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l6f = s0f;
s0f = l1f;
s1f = l3f;
s0f = s0f * s1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l7f = s0f;
s0f = l1f;
s1f = l4f;
s0f = s0f * s1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l8f = s0f;
s0f = l6f;
s1f = l6f;
s0f = s0f * s1f;
s1f = l7f;
s2f = l7f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l8f;
s2f = l8f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l9f = s0f;
s0f = l9f;
s1f = l9f;
s0f = s0f * s1f;
s1f = f32::from_bits(0x41c00000);
s0f = s0f / s1f;
s1f = f32::from_bits(0x322bcc77);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 82; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0f = f32::from_bits(0x3f800000);
s1f = l9f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = s0f - s1f;
l14f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l9f;
s2f = f32::from_bits(0x40c00000);
s1f = s1f / s2f;
s0f = s0f - s1f;
l10f = s0f;
pc = 112; continue 'run;
}
82 => {
s0f = l9f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l15f = s0f;
s0f = l15f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l16f = s0f;
s0f = l16f;
s1f = l15f;
s0f = s0f / s1f;
l10f = s0f;
s0f = l16f;
s1f = l15f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l14f = s0f;
pc = 112; continue 'run;
}
112 => {
s0f = l6f;
s1f = l10f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l7f;
s1f = l10f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l8f;
s1f = l10f;
s0f = s0f * s1f;
l13f = s0f;
s0a = l5a.clone();
s1f = l14f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3f = l11f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l12f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s7f = l13f;
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l14f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4f = l11f;
s4f = -s4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6f = l12f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s8f = l13f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "x", "F", &s9a)?.f();
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = l14f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5f = l11f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l12f;
s7f = -s7f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "x", "F", &s8a)?.f();
s9f = l13f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "w", "F", &s10a)?.f();
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4f = l14f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s6f = l11f;
s6f = -s6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "x", "F", &s7a)?.f();
s8f = l12f;
s8f = -s8f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "y", "F", &s9a)?.f();
s10f = l13f;
s10f = -s10f;
s11a = l0a.clone();
s11f = rt.get_field("org/joml/Quaternionf", "z", "F", &s11a)?.f();
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "nlerp", "(Lorg/joml/Quaternionfc;FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m206(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s0i: i32 = 0i32;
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
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "w", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s7a.clone())])?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l4f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l2f;
s0f = s0f - s1f;
l5f = s0f;
s0f = l4f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 68; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0f = l2f;
pc = 70; continue 'run;
}
68 => {
s0f = l2f;
s0f = -s0f;
pc = 70; continue 'run;
}
70 => {
l6f = s0f;
s0a = l3a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3f = l6f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l6f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s3f = l6f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l6f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l3a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l3a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3a = l3a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l3a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5a = l3a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l3a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "w", "F", &s6a)?.f();
s7a = l3a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0a = l3a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l7f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m208(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1a: Ref = None;
let mut l20f: f32 = 0f32;
let mut l21f: f32 = 0f32;
let mut l22f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
l8f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
l10f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
l11f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
l12f = s0f;
s0f = l5f;
s1f = l9f;
s2f = l6f;
s3f = l10f;
s4f = l7f;
s5f = l11f;
s6f = l8f;
s7f = l12f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l13f = s0f;
s0f = l13f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l14f = s0f;
s0f = f32::from_bits(0x3f7fffef);
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 107; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l4a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
107 => {
s0f = l2f;
l15f = s0f;
pc = 110; continue 'run;
}
110 => {
s0f = l14f;
s1f = l3f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 433; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0f = f32::from_bits(0x3f000000);
l16f = s0f;
s0f = l13f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 133; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0f = f32::from_bits(0x3f000000);
pc = 136; continue 'run;
}
133 => {
s0f = f32::from_bits(0xbf000000);
pc = 136; continue 'run;
}
136 => {
l17f = s0f;
s0f = l15f;
s1f = f32::from_bits(0x3f000000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 271; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0f = l16f;
s1f = l9f;
s2f = l17f;
s3f = l5f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l9f = s0f;
s0f = l16f;
s1f = l10f;
s2f = l17f;
s3f = l6f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l10f = s0f;
s0f = l16f;
s1f = l11f;
s2f = l17f;
s3f = l7f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l11f = s0f;
s0f = l16f;
s1f = l12f;
s2f = l17f;
s3f = l8f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l12f = s0f;
s0f = l9f;
s1f = l9f;
s2f = l10f;
s3f = l10f;
s4f = l11f;
s5f = l11f;
s6f = l12f;
s7f = l12f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l18f = s0f;
s0f = l9f;
s1f = l18f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l10f;
s1f = l18f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l11f;
s1f = l18f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l12f;
s1f = l18f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l15f;
s1f = l15f;
s0f = s0f + s1f;
l15f = s0f;
pc = 395; continue 'run;
}
271 => {
s0f = l16f;
s1f = l5f;
s2f = l17f;
s3f = l9f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l5f = s0f;
s0f = l16f;
s1f = l6f;
s2f = l17f;
s3f = l10f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l6f = s0f;
s0f = l16f;
s1f = l7f;
s2f = l17f;
s3f = l11f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l7f = s0f;
s0f = l16f;
s1f = l8f;
s2f = l17f;
s3f = l12f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l8f = s0f;
s0f = l5f;
s1f = l5f;
s2f = l6f;
s3f = l6f;
s4f = l7f;
s5f = l7f;
s6f = l8f;
s7f = l8f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l18f = s0f;
s0f = l5f;
s1f = l18f;
s0f = s0f * s1f;
l5f = s0f;
s0f = l6f;
s1f = l18f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l7f;
s1f = l18f;
s0f = s0f * s1f;
l7f = s0f;
s0f = l8f;
s1f = l18f;
s0f = s0f * s1f;
l8f = s0f;
s0f = l15f;
s1f = l15f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f - s1f;
l15f = s0f;
pc = 395; continue 'run;
}
395 => {
s0f = l5f;
s1f = l9f;
s2f = l6f;
s3f = l10f;
s4f = l7f;
s5f = l11f;
s6f = l8f;
s7f = l12f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l13f = s0f;
s0f = l13f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
l14f = s0f;
pc = 110; continue 'run;
}
433 => {
s0f = f32::from_bits(0x3f800000);
s1f = l15f;
s0f = s0f - s1f;
l16f = s0f;
s0f = l13f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 451; continue 'run; }
pc = 446; continue 'run;
}
446 => {
s0f = l15f;
pc = 454; continue 'run;
}
451 => {
s0f = l15f;
s0f = -s0f;
pc = 454; continue 'run;
}
454 => {
l17f = s0f;
s0f = l16f;
s1f = l5f;
s2f = l17f;
s3f = l9f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l18f = s0f;
s0f = l16f;
s1f = l6f;
s2f = l17f;
s3f = l10f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l19f = s0f;
s0f = l16f;
s1f = l7f;
s2f = l17f;
s3f = l11f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l20f = s0f;
s0f = l16f;
s1f = l8f;
s2f = l17f;
s3f = l12f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l21f = s0f;
s0f = l18f;
s1f = l18f;
s2f = l19f;
s3f = l19f;
s4f = l20f;
s5f = l20f;
s6f = l21f;
s7f = l21f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l22f = s0f;
s0a = l4a.clone();
s1f = l18f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m209(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "nlerpIterative", "(Lorg/joml/Quaternionfc;FFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m211(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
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
s7a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lookAlong", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m212(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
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
s7a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lookAlong", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m213(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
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
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4f = l4f;
s5f = l5f;
s6f = l6f;
s7a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lookAlong", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m214(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l25f: f32 = 0f32;
let mut l26f: f32 = 0f32;
let mut l27f: f32 = 0f32;
let mut l28f: f32 = 0f32;
let mut l29f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l30f: f32 = 0f32;
let mut l31f: f32 = 0f32;
let mut l32f: f32 = 0f32;
let mut l33f: f32 = 0f32;
let mut l34f: f32 = 0f32;
let mut l35f: f32 = 0f32;
let mut l36f: f32 = 0f32;
let mut l37f: f32 = 0f32;
let mut l38f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5f = args.get(5).map_or(0f32, |value| value.f());
    l6f = args.get(6).map_or(0f32, |value| value.f());
    l7a = args.get(7).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = l1f;
s0f = s0f * s1f;
s1f = l2f;
s2f = l2f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l3f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l1f;
s0f = -s0f;
s1f = l8f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l2f;
s0f = -s0f;
s1f = l8f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l3f;
s0f = -s0f;
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l5f;
s1f = l11f;
s0f = s0f * s1f;
s1f = l6f;
s2f = l10f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l12f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
s1f = l4f;
s2f = l11f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l13f = s0f;
s0f = l4f;
s1f = l10f;
s0f = s0f * s1f;
s1f = l5f;
s2f = l9f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l14f = s0f;
s0f = l12f;
s1f = l12f;
s0f = s0f * s1f;
s1f = l13f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l14f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l15f = s0f;
s0f = l12f;
s1f = l15f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l13f;
s1f = l15f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l14f;
s1f = l15f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l10f;
s1f = l14f;
s0f = s0f * s1f;
s1f = l11f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l16f = s0f;
s0f = l11f;
s1f = l12f;
s0f = s0f * s1f;
s1f = l9f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l17f = s0f;
s0f = l9f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l10f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l18f = s0f;
s0f = l12f;
s0f = -s0f;
s1f = l17f;
s2f = l13f;
s3f = l16f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l19f = s0f;
s0f = l14f;
s0f = -s0f;
s1f = l16f;
s2f = l12f;
s3f = l18f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l20f = s0f;
s0f = l13f;
s0f = -s0f;
s1f = l18f;
s2f = l14f;
s3f = l17f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l21f = s0f;
s0f = l19f;
s1f = l11f;
s1f = -s1f;
s2f = l20f;
s3f = l10f;
s3f = -s3f;
s4f = l21f;
s5f = l9f;
s5f = -s5f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l22f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l22f;
s0f = s0f / s1f;
l23f = s0f;
s0f = l17f;
s1f = l11f;
s1f = -s1f;
s2f = l10f;
s3f = l18f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l24f = s0f;
s0f = l10f;
s0f = -s0f;
s1f = l14f;
s1f = -s1f;
s2f = l13f;
s3f = l11f;
s3f = -s3f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l25f = s0f;
s0f = l21f;
s1f = l23f;
s0f = s0f * s1f;
l26f = s0f;
s0f = l9f;
s0f = -s0f;
s1f = l18f;
s2f = l16f;
s2f = -s2f;
s3f = l11f;
s3f = -s3f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l27f = s0f;
s0f = l12f;
s0f = -s0f;
s1f = l11f;
s1f = -s1f;
s2f = l9f;
s3f = l14f;
s3f = -s3f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l28f = s0f;
s0f = l20f;
s1f = l23f;
s0f = s0f * s1f;
l29f = s0f;
s0f = l16f;
s1f = l10f;
s1f = -s1f;
s2f = l9f;
s3f = l17f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l30f = s0f;
s0f = l9f;
s0f = -s0f;
s1f = l13f;
s1f = -s1f;
s2f = l12f;
s3f = l10f;
s3f = -s3f;
s2f = s2f * s3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l23f;
s0f = s0f * s1f;
l31f = s0f;
s0f = l19f;
s1f = l23f;
s0f = s0f * s1f;
l32f = s0f;
s0f = l24f;
s1f = l28f;
s0f = s0f + s1f;
s1f = l32f;
s0f = s0f + s1f;
l38f = s0f;
s0f = l38f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 443; continue 'run; }
pc = 387; continue 'run;
}
387 => {
s0f = l38f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l33f = s0f;
s0f = l33f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l37f = s0f;
s0f = f32::from_bits(0x3f000000);
s1f = l33f;
s0f = s0f / s1f;
l33f = s0f;
s0f = l29f;
s1f = l31f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l34f = s0f;
s0f = l30f;
s1f = l26f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l35f = s0f;
s0f = l25f;
s1f = l27f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l36f = s0f;
pc = 650; continue 'run;
}
443 => {
s0f = l24f;
s1f = l28f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 521; continue 'run; }
pc = 451; continue 'run;
}
451 => {
s0f = l24f;
s1f = l32f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 521; continue 'run; }
pc = 459; continue 'run;
}
459 => {
s0f = l24f;
s1f = l28f;
s2f = l32f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l33f = s0f;
s0f = l33f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l34f = s0f;
s0f = f32::from_bits(0x3f000000);
s1f = l33f;
s0f = s0f / s1f;
l33f = s0f;
s0f = l27f;
s1f = l25f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l35f = s0f;
s0f = l26f;
s1f = l30f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l36f = s0f;
s0f = l29f;
s1f = l31f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l37f = s0f;
pc = 650; continue 'run;
}
521 => {
s0f = l28f;
s1f = l32f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 591; continue 'run; }
pc = 529; continue 'run;
}
529 => {
s0f = l28f;
s1f = l32f;
s2f = l24f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l33f = s0f;
s0f = l33f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l35f = s0f;
s0f = f32::from_bits(0x3f000000);
s1f = l33f;
s0f = s0f / s1f;
l33f = s0f;
s0f = l31f;
s1f = l29f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l36f = s0f;
s0f = l27f;
s1f = l25f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l34f = s0f;
s0f = l30f;
s1f = l26f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l37f = s0f;
pc = 650; continue 'run;
}
591 => {
s0f = l32f;
s1f = l24f;
s2f = l28f;
s1f = s1f + s2f;
s0f = s0f - s1f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l33f = s0f;
s0f = l33f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l36f = s0f;
s0f = f32::from_bits(0x3f000000);
s1f = l33f;
s0f = s0f / s1f;
l33f = s0f;
s0f = l26f;
s1f = l30f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l34f = s0f;
s0f = l31f;
s1f = l29f;
s0f = s0f + s1f;
s1f = l33f;
s0f = s0f * s1f;
l35f = s0f;
s0f = l25f;
s1f = l27f;
s0f = s0f - s1f;
s1f = l33f;
s0f = s0f * s1f;
l37f = s0f;
pc = 650; continue 'run;
}
650 => {
s0a = l7a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l34f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l37f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l36f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l35f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l35f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l36f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l37f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l34f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l36f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l35f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l34f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l37f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l37f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l34f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l35f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l36f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m215(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l25f: f32 = 0f32;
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
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7f: f32 = 0f32;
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
s0f = l1f;
s1f = l1f;
s2f = l2f;
s3f = l2f;
s4f = l3f;
s5f = l3f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l4f;
s1f = l4f;
s2f = l5f;
s3f = l5f;
s4f = l6f;
s5f = l6f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l1f;
s1f = l7f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l2f;
s1f = l7f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l3f;
s1f = l7f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l4f;
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l5f;
s1f = l8f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l6f;
s1f = l8f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l9f;
s1f = l12f;
s0f = s0f * s1f;
s1f = l10f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l11f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l15f = s0f;
s0f = l15f;
s1f = f32::from_bits(0xbf7fffef);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 212; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0f = l10f;
l16f = s0f;
s0f = l9f;
s0f = -s0f;
l17f = s0f;
s0f = f32::from_bits(0x0);
l18f = s0f;
s0f = f32::from_bits(0x0);
l19f = s0f;
s0f = l16f;
s1f = l16f;
s0f = s0f * s1f;
s1f = l17f;
s2f = l17f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 155; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0f = f32::from_bits(0x0);
l16f = s0f;
s0f = l11f;
l17f = s0f;
s0f = l10f;
s0f = -s0f;
l18f = s0f;
s0f = f32::from_bits(0x0);
l19f = s0f;
pc = 155; continue 'run;
}
155 => {
s0f = l16f;
s1f = l16f;
s0f = s0f * s1f;
s1f = l17f;
s2f = l17f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l18f;
s2f = l18f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l20f = s0f;
s0a = l0a.clone();
s1f = l16f;
s2f = l20f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l17f;
s2f = l20f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l18f;
s2f = l20f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 363; continue 'run;
}
212 => {
s0f = f32::from_bits(0x3f800000);
s1f = l15f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l20f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l20f;
s0f = s0f / s1f;
l21f = s0f;
s0f = l10f;
s1f = l14f;
s0f = s0f * s1f;
s1f = l11f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l22f = s0f;
s0f = l11f;
s1f = l12f;
s0f = s0f * s1f;
s1f = l9f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l23f = s0f;
s0f = l9f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l10f;
s2f = l12f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l24f = s0f;
s0f = l22f;
s1f = l21f;
s0f = s0f * s1f;
l16f = s0f;
s0f = l23f;
s1f = l21f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l24f;
s1f = l21f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l20f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l19f = s0f;
s0f = l16f;
s1f = l16f;
s2f = l17f;
s3f = l17f;
s4f = l18f;
s5f = l18f;
s6f = l19f;
s7f = l19f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l25f = s0f;
s0a = l0a.clone();
s1f = l16f;
s2f = l25f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l17f;
s2f = l25f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l18f;
s2f = l25f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l19f;
s2f = l25f;
s1f = s1f * s2f;
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
pc = 363; continue 'run;
}
363 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m216(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationTo", "(FFFFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m217(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l25f: f32 = 0f32;
let mut l26f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7a: Ref = None;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4f = args.get(4).map_or(0f32, |value| value.f());
    l5f = args.get(5).map_or(0f32, |value| value.f());
    l6f = args.get(6).map_or(0f32, |value| value.f());
    l7a = args.get(7).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = l1f;
s2f = l2f;
s3f = l2f;
s4f = l3f;
s5f = l3f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l4f;
s1f = l4f;
s2f = l5f;
s3f = l5f;
s4f = l6f;
s5f = l6f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l9f = s0f;
s0f = l1f;
s1f = l8f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l2f;
s1f = l8f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l3f;
s1f = l8f;
s0f = s0f * s1f;
l12f = s0f;
s0f = l4f;
s1f = l9f;
s0f = s0f * s1f;
l13f = s0f;
s0f = l5f;
s1f = l9f;
s0f = s0f * s1f;
l14f = s0f;
s0f = l6f;
s1f = l9f;
s0f = s0f * s1f;
l15f = s0f;
s0f = l10f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l11f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l12f;
s2f = l15f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l16f = s0f;
s0f = l16f;
s1f = f32::from_bits(0xbf7fffef);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 201; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0f = l11f;
l17f = s0f;
s0f = l10f;
s0f = -s0f;
l18f = s0f;
s0f = f32::from_bits(0x0);
l19f = s0f;
s0f = f32::from_bits(0x0);
l20f = s0f;
s0f = l17f;
s1f = l17f;
s0f = s0f * s1f;
s1f = l18f;
s2f = l18f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i != 0 { pc = 155; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0f = f32::from_bits(0x0);
l17f = s0f;
s0f = l12f;
l18f = s0f;
s0f = l11f;
s0f = -s0f;
l19f = s0f;
s0f = f32::from_bits(0x0);
l20f = s0f;
pc = 155; continue 'run;
}
155 => {
s0f = l17f;
s1f = l17f;
s0f = s0f * s1f;
s1f = l18f;
s2f = l18f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l19f;
s2f = l19f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l21f = s0f;
s0f = l17f;
s1f = l21f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l18f;
s1f = l21f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l19f;
s1f = l21f;
s0f = s0f * s1f;
l19f = s0f;
pc = 344; continue 'run;
}
201 => {
s0f = f32::from_bits(0x3f800000);
s1f = l16f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s0f)]))?.f();
l21f = s0f;
s0f = f32::from_bits(0x3f800000);
s1f = l21f;
s0f = s0f / s1f;
l22f = s0f;
s0f = l11f;
s1f = l15f;
s0f = s0f * s1f;
s1f = l12f;
s2f = l14f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l23f = s0f;
s0f = l12f;
s1f = l13f;
s0f = s0f * s1f;
s1f = l10f;
s2f = l15f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l24f = s0f;
s0f = l10f;
s1f = l14f;
s0f = s0f * s1f;
s1f = l11f;
s2f = l13f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l25f = s0f;
s0f = l23f;
s1f = l22f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l24f;
s1f = l22f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l25f;
s1f = l22f;
s0f = s0f * s1f;
l19f = s0f;
s0f = l21f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l20f = s0f;
s0f = l17f;
s1f = l17f;
s2f = l18f;
s3f = l18f;
s4f = l19f;
s5f = l19f;
s6f = l20f;
s7f = l20f;
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l26f = s0f;
s0f = l17f;
s1f = l26f;
s0f = s0f * s1f;
l17f = s0f;
s0f = l18f;
s1f = l26f;
s0f = s0f * s1f;
l18f = s0f;
s0f = l19f;
s1f = l26f;
s0f = s0f * s1f;
l19f = s0f;
s0f = l20f;
s1f = l26f;
s0f = s0f * s1f;
l20f = s0f;
pc = 344; continue 'run;
}
344 => {
s0a = l7a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l17f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l20f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l19f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l18f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l18f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l19f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l20f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l17f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l19f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l18f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l17f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l20f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l20f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l17f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l18f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l19f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m218(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4f: f32 = 0f32;
let mut s5f: f32 = 0f32;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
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
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4f = l4f;
s5f = l5f;
s6f = l6f;
s7a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateTo", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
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
s7a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateTo", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m220(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s7a: Ref = None;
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
s7a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateTo", "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f), Value::F(s6f), Value::R(s7a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m221(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateX", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m222(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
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
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l4f;
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4f = l3f;
s3f = s3f * s4f;
s2f = s2f + s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4f = l4f;
s3f = s3f * s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "y", "F", &s4a)?.f();
s5f = l3f;
s4f = s4f * s5f;
s3f = s3f - s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l3f;
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m223(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateY", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m224(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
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
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4f = l4f;
s3f = s3f * s4f;
s2f = s2f + s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l3f;
s3f = s3f * s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s3f = s3f + s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l3f;
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m225(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateZ", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m226(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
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
let mut s6f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s2f = f32::from_bits(0x3f000000);
s1f = s1f * s2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l4f;
s2f = s2f * s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l3f;
s3f = s3f * s4f;
s2f = s2f - s3f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l3f;
s3f = s3f * s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s3f = s3f + s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l4f;
s4f = s4f * s5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6f = l3f;
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m227(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateLocalX", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m228(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l3f = s0f;
s0f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2f = l4f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l5f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s3f = l4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f - s3f;
s3f = l5f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s4f = l4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s4f = s4f * s5f;
s3f = s3f + s4f;
s4f = l5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s4f = s4f * s5f;
s5f = l4f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m229(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateLocalY", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m230(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l3f = s0f;
s0f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2f = l4f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2f = l5f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s3f = l4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f + s3f;
s3f = l5f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s4f = l4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s4f = s4f * s5f;
s3f = s3f - s4f;
s4f = l5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s4f = s4f * s5f;
s5f = l4f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m231(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateLocalZ", "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m232(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3f000000);
s0f = s0f * s1f;
l3f = s0f;
s0f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l3f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0a = l2a.clone();
s1f = l5f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2f = l4f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = l5f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s3f = l4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s3f = s3f * s4f;
s2f = s2f + s3f;
s3f = l5f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "z", "F", &s4a)?.f();
s3f = s3f * s4f;
s4f = l4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s4f = s4f * s5f;
s3f = s3f + s4f;
s4f = l5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s4f = s4f * s5f;
s5f = l4f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "z", "F", &s6a)?.f();
s5f = s5f * s6f;
s4f = s4f - s5f;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m233(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l1f: f32 = 0f32;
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
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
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
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l6f = s0f;
s0f = l6f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
l7f = s0f;
s0f = l2f;
s1f = l2f;
s2f = l3f;
s3f = l3f;
s4f = l4f;
s5f = l4f;
s4f = s4f * s5f;
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l8f = s0f;
s0f = l2f;
s1f = l8f;
s0f = s0f * s1f;
s1f = l7f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l3f;
s1f = l8f;
s0f = s0f * s1f;
s1f = l7f;
s0f = s0f * s1f;
l10f = s0f;
s0f = l4f;
s1f = l8f;
s0f = s0f * s1f;
s1f = l7f;
s0f = s0f * s1f;
l11f = s0f;
s0f = l7f;
s1f = l6f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m10"), &[Value::F(s0f), Value::F(s1f)]))?.f();
l12f = s0f;
s0a = l5a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2f = l9f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4f = l12f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6f = l11f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s7f = -s7f;
s8f = l10f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l10f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "x", "F", &s4a)?.f();
s4f = -s4f;
s5f = l11f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "y", "F", &s6a)?.f();
s7f = l12f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "z", "F", &s8a)?.f();
s9f = l9f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4f = l11f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6f = l10f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s7f = -s7f;
s8f = l9f;
s9a = l0a.clone();
s9f = rt.get_field("org/joml/Quaternionf", "z", "F", &s9a)?.f();
s10f = l12f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/Quaternionf", "w", "F", &s4a)?.f();
s5f = l12f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/Quaternionf", "x", "F", &s6a)?.f();
s6f = -s6f;
s7f = l9f;
s8a = l0a.clone();
s8f = rt.get_field("org/joml/Quaternionf", "y", "F", &s8a)?.f();
s8f = -s8f;
s9f = l10f;
s10a = l0a.clone();
s10f = rt.get_field("org/joml/Quaternionf", "z", "F", &s10a)?.f();
s10f = -s10f;
s11f = l11f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m234(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateAxis", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m235(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s5a: Ref = None;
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
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l2a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l2a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateAxis", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m236(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotateAxis", "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::R(s5a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m237(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "toString", "(Ljava/text/NumberFormat;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m12"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m238(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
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

pub fn m239(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m240(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Quaternionf", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m241(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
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

pub fn m242(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.check_cast(s0a.take(), "org/joml/Quaternionf")?;
l2a = s0a.take();
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 88; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
88 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 107; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
107 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m243(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "difference", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m244(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10a: Ref = None;
let mut s10f: f32 = 0f32;
let mut s11a: Ref = None;
let mut s11f: f32 = 0f32;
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
let mut s8a: Ref = None;
let mut s8f: f32 = 0f32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lengthSquared", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f / s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f * s1f;
l7f = s0f;
s0a = l2a.clone();
s1f = l7f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3f = l4f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s4a.clone())])?.f();
s5f = l5f;
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s7f = l6f;
s7f = -s7f;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s8a.clone())])?.f();
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l7f;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s3a.clone())])?.f();
s4f = l4f;
s4f = -s4f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l5f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l6f;
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s9a.clone())])?.f();
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = l7f;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s5f = l4f;
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s6a.clone())])?.f();
s7f = l5f;
s7f = -s7f;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s8a.clone())])?.f();
s9f = l6f;
s10a = l1a.clone();
s10f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s10a.clone())])?.f();
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4f = l7f;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s5a.clone())])?.f();
s6f = l4f;
s6f = -s6f;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s7a.clone())])?.f();
s8f = l5f;
s8f = -s8f;
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s9a.clone())])?.f();
s10f = l6f;
s10f = -s10f;
s11a = l1a.clone();
s11f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s11a.clone())])?.f();
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m245(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lengthSquared", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f / s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f + s1f;
l7f = s0f;
s0f = l5f;
s1f = l5f;
s0f = s0f + s1f;
l8f = s0f;
s0a = l1a.clone();
s1f = l4f;
s1f = -s1f;
s2f = l7f;
s1f = s1f * s2f;
s2f = l5f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s2f = l7f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s2f = l8f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m246(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m247(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lengthSquared", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f / s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l3f;
s1f = l3f;
s0f = s0f + s1f;
l7f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f + s1f;
l8f = s0f;
s0f = l5f;
s1f = l5f;
s0f = s0f + s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l3f;
s2f = l8f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s1f = -s1f;
s2f = l7f;
s1f = s1f * s2f;
s2f = l5f;
s3f = l9f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m248(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f + s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l4f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "z", "F", &s2a)?.f();
s3f = l4f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m249(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "lengthSquared", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f / s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0f = -s0f;
s1f = l2f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l3f;
s1f = l3f;
s0f = s0f + s1f;
l7f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f + s1f;
l8f = s0f;
s0f = l5f;
s1f = l5f;
s0f = s0f + s1f;
l9f = s0f;
s0a = l1a.clone();
s1f = l3f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l4f;
s2f = l9f;
s1f = s1f * s2f;
s2f = l6f;
s3f = l7f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1f = l3f;
s1f = -s1f;
s2f = l7f;
s1f = s1f * s2f;
s2f = l4f;
s3f = l8f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m250(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f + s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l4f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "w", "F", &s2a)?.f();
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s1f = -s1f;
s2f = l2f;
s1f = s1f * s2f;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Quaternionf", "y", "F", &s2a)?.f();
s3f = l3f;
s2f = s2f * s3f;
s1f = s1f - s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f + s2f;
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m251(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "conjugateBy", "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m252(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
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
let mut s8f: f32 = 0f32;
let mut s9f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "lengthSquared", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f / s1f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s0f = -s0f;
s1f = l3f;
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1f = l3f;
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "w", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "z", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s6f = -s6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "y", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l8f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s2f = -s2f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "z", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "w", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "x", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s4f = -s4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "w", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l10f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s2f = -s2f;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Quaternionf", "x", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s4a.clone())])?.f();
s4f = -s4f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/Quaternionf", "y", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s6f = -s6f;
s7a = l0a.clone();
s7f = rt.get_field("org/joml/Quaternionf", "z", "F", &s7a)?.f();
s6f = s6f * s7f;
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l11f = s0f;
s0a = l2a.clone();
s1f = l11f;
s2f = l4f;
s3f = l8f;
s4f = l7f;
s5f = l9f;
s6f = l6f;
s7f = l10f;
s7f = -s7f;
s8f = l5f;
s7f = s7f * s8f;
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
s2f = l11f;
s3f = l5f;
s4f = l8f;
s4f = -s4f;
s5f = l6f;
s6f = l9f;
s7f = l7f;
s8f = l10f;
s9f = l4f;
s8f = s8f * s9f;
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s2f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s2f), Value::F(s3f), Value::F(s4f)]))?.f();
s3f = l11f;
s4f = l6f;
s5f = l8f;
s6f = l5f;
s7f = l9f;
s7f = -s7f;
s8f = l4f;
s9f = l10f;
s10f = l7f;
s9f = s9f * s10f;
s7f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s7f), Value::F(s8f), Value::F(s9f)]))?.f();
s5f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s5f), Value::F(s6f), Value::F(s7f)]))?.f();
s3f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s3f), Value::F(s4f), Value::F(s5f)]))?.f();
s4f = l11f;
s5f = l7f;
s6f = l8f;
s6f = -s6f;
s7f = l4f;
s8f = l9f;
s8f = -s8f;
s9f = l5f;
s10f = l10f;
s10f = -s10f;
s11f = l6f;
s10f = s10f * s11f;
s8f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s8f), Value::F(s9f), Value::F(s10f)]))?.f();
s6f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s6f), Value::F(s7f), Value::F(s8f)]))?.f();
s4f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m62"), &[Value::F(s4f), Value::F(s5f), Value::F(s6f)]))?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(FFFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m253(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m61"), &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 1i32;
pc = 45; continue 'run;
}
44 => {
s0i = 0i32;
pc = 45; continue 'run;
}
45 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m254(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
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
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m15"), &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 102; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
102 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m255(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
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
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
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
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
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
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l4f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 65; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
65 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m256(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    name: "org/joml/Quaternionf",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Quaternionfc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDDD)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FFFF)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaternionfc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaterniondc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4f;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()F", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()F", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "z", descriptor: "()F", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "w", descriptor: "()F", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/Quaternionf;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(Lorg/joml/Quaternionfc;)F", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angle", descriptor: "()F", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;)Lorg/joml/Matrix4x3f;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix3f", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix3f", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix4f", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix4f", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix4x3f", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsMatrix4x3f", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Quaternionf;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/FloatBuffer;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/FloatBuffer;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAngleAxis", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAngleAxis", descriptor: "(DDDD)Lorg/joml/Quaternionf;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAxis", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAxis", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAxis", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationX", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationY", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZ", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(FFFFFFFFF)V", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(FFFFFFFFF)V", is_static: false, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(DDDDDDDDD)V", is_static: false, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(DDDDDDDDD)V", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleRad", descriptor: "(Lorg/joml/Vector3fc;F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleRad", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleDeg", descriptor: "(Lorg/joml/Vector3fc;F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleDeg", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m102 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m104 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m106 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m107 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m108 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m109 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m114 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m116 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m119 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m120 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m122 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m123 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(FFFLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m126 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m127 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m128 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m129 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m130 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m131 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m132 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m133 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m134 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m135 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m136 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(FFFLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m137 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m138 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m139 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m140 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m141 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m142 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m146 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m147 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m148 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m149 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m150 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m151 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m152 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m153 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(FFFLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m154 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(FFFLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m155 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m156 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m157 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m158 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m159 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m160 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m161 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m162 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m163 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m164 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m165 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(FFFLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m166 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(FFFLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m167 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m168 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: Some(m169 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m170 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m171 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m172 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: Some(m173 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m174 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "()Lorg/joml/Quaternionf;", is_static: false, code: Some(m175 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m176 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m177 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m178 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m179 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugate", descriptor: "()Lorg/joml/Quaternionf;", is_static: false, code: Some(m180 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugate", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m181 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "()Lorg/joml/Quaternionf;", is_static: false, code: Some(m182 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m183 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m184 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m185 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m186 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m187 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(FFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m188 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesXYZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m189 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZYX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m190 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZXY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m191 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesYXZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m192 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "()F", is_static: false, code: Some(m193 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationXYZ", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m194 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZYX", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m195 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationYXZ", descriptor: "(FFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m196 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "(Lorg/joml/Quaternionfc;F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m197 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "(Lorg/joml/Quaternionfc;FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m198 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "([Lorg/joml/Quaternionf;[FLorg/joml/Quaternionf;)Lorg/joml/Quaternionfc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m200 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m201 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m202 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integrate", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m203 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integrate", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m204 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "(Lorg/joml/Quaternionfc;F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m205 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "(Lorg/joml/Quaternionfc;FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m206 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "([Lorg/joml/Quaternionfc;[FLorg/joml/Quaternionf;)Lorg/joml/Quaternionfc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "(Lorg/joml/Quaternionfc;FFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m208 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "(Lorg/joml/Quaternionfc;FF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m209 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "([Lorg/joml/Quaternionf;[FFLorg/joml/Quaternionf;)Lorg/joml/Quaternionfc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m211 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m212 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(FFFFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m213 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m214 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(FFFFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m215 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m216 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(FFFFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m217 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(FFFFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m218 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m219 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m220 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m221 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m222 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m223 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m224 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m225 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m226 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m227 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m228 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m229 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m230 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(F)Lorg/joml/Quaternionf;", is_static: false, code: Some(m231 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(FLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m232 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FFFFLorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m233 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FLorg/joml/Vector3fc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m234 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m235 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(FFFF)Lorg/joml/Quaternionf;", is_static: false, code: Some(m236 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m237 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: Some(m238 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m239 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m240 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m241 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m242 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m243 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m244 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m245 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m246 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m247 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m248 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m249 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m250 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugateBy", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m251 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugateBy", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m252 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: Some(m253 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Quaternionfc;F)Z", is_static: false, code: Some(m254 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(FFFF)Z", is_static: false, code: Some(m255 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m256 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "w", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
