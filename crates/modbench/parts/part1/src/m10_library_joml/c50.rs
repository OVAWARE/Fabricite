#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isInfinite", "(F)Z", &[Value::F(s0f)])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 94; continue 'run;
}
58 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 94; continue 'run;
}
94 => {
s0a = l0a.clone();
s1f = l2f;
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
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
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 38; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s1f = f32::from_bits(0x40c90fdb);
s2f = l1f;
s3f = f32::from_bits(0x40c90fdb);
s2f = s2f % s3f;
s1f = s1f + s2f;
pc = 39; continue 'run;
}
38 => {
s1f = l1f;
pc = 39; continue 'run;
}
39 => {
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m10_library_joml::c50::m3, &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 56; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s1f = f32::from_bits(0x40c90fdb);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s2a)?.f();
s3f = f32::from_bits(0x40c90fdb);
s2f = s2f % s3f;
s1f = s1f + s2f;
pc = 60; continue 'run;
}
56 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
pc = 60; continue 'run;
}
60 => {
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "x", "D", &s1a)?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "y", "D", &s1a)?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "z", "D", &s1a)?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "angle", "D", &s1a)?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 60; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s1f = f32::from_bits(0x40c90fdb);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s2a)?.f();
s3f = f32::from_bits(0x40c90fdb);
s2f = s2f % s3f;
s1f = s1f + s2f;
pc = 64; continue 'run;
}
60 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
pc = 64; continue 'run;
}
64 => {
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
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
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l4f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s1f = f32::from_bits(0x40c90fdb);
s2f = l1f;
s3f = f32::from_bits(0x40c90fdb);
s2f = s2f % s3f;
s1f = s1f + s2f;
pc = 35; continue 'run;
}
34 => {
s1f = l1f;
pc = 35; continue 'run;
}
35 => {
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4f", "set", "(FFFF)Lorg/joml/AxisAngle4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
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
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = f32::from_bits(0x3f800000);
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isInfinite", "(F)Z", &[Value::F(s0f)])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 90; continue 'run;
}
54 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 90; continue 'run;
}
90 => {
s0a = l0a.clone();
s1f = l2f;
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "w", "()D", &[Value::R(s0a.clone())])?.d();
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m22"), &[Value::D(s0d)]))?.d();
l2d = s0d;
s0d = f64::from_bits(0x3ff0000000000000);
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "w", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "w", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l4d = s0d;
s0d = l4d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 56; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 98; continue 'run;
}
56 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s2d = l4d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s2d = l4d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Quaterniondc", "z", "()D", &[Value::R(s1a.clone())])?.d();
s2d = l4d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 98; continue 'run;
}
98 => {
s0a = l0a.clone();
s1d = l2d;
s2d = l2d;
s1d = s1d + s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
l2f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s0a.clone())])?.f();
l6f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s0a.clone())])?.f();
l7f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
l8f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s0a.clone())])?.f();
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s0a.clone())])?.f();
l10f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l11f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l12f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3fc", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l13f = s0f;
s0f = l2f;
s1f = l11f;
s0f = s0f * s1f;
l2f = s0f;
s0f = l3f;
s1f = l11f;
s0f = s0f * s1f;
l3f = s0f;
s0f = l4f;
s1f = l11f;
s0f = s0f * s1f;
l4f = s0f;
s0f = l5f;
s1f = l12f;
s0f = s0f * s1f;
l5f = s0f;
s0f = l6f;
s1f = l12f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l7f;
s1f = l12f;
s0f = s0f * s1f;
l7f = s0f;
s0f = l8f;
s1f = l13f;
s0f = s0f * s1f;
l8f = s0f;
s0f = l9f;
s1f = l13f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l10f;
s1f = l13f;
s0f = s0f * s1f;
l10f = s0f;
s0f = f32::from_bits(0x38d1b717);
l14f = s0f;
s0f = f32::from_bits(0x3a83126f);
l15f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 288; continue 'run;
}
288 => {
s0f = l8f;
s1f = l4f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 302; continue 'run;
}
302 => {
s0f = l9f;
s1f = l7f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 316; continue 'run;
}
316 => {
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 329; continue 'run;
}
329 => {
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 343; continue 'run;
}
343 => {
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 357; continue 'run;
}
357 => {
s0f = l2f;
s1f = l6f;
s0f = s0f + s1f;
s1f = l10f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40400000);
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 376; continue 'run;
}
376 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
398 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x40490fdb);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0f = l2f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l16f = s0f;
s0f = l6f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l17f = s0f;
s0f = l10f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l18f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l19f = s0f;
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l20f = s0f;
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l21f = s0f;
s0f = l16f;
s1f = l17f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 464; continue 'run;
}
464 => {
s0f = l16f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 472; continue 'run;
}
472 => {
s0a = l0a.clone();
s1f = l16f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
510 => {
s0f = l17f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 556; continue 'run; }
pc = 518; continue 'run;
}
518 => {
s0a = l0a.clone();
s1f = l17f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
556 => {
s0a = l0a.clone();
s1f = l18f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
591 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
593 => {
s0f = l7f;
s1f = l9f;
s0f = s0f - s1f;
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l8f;
s3f = l4f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l3f;
s3f = l5f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l16f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f - s2f;
s2f = f32::from_bits(0x40000000);
s1f = s1f / s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10d: f64 = 0f64;
let mut l12d: f64 = 0f64;
let mut l14d: f64 = 0f64;
let mut l16d: f64 = 0f64;
let mut l18d: f64 = 0f64;
let mut l1a: Ref = None;
let mut l20d: f64 = 0f64;
let mut l22d: f64 = 0f64;
let mut l24d: f64 = 0f64;
let mut l26d: f64 = 0f64;
let mut l28d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l30d: f64 = 0f64;
let mut l32d: f64 = 0f64;
let mut l34d: f64 = 0f64;
let mut l36d: f64 = 0f64;
let mut l38d: f64 = 0f64;
let mut l40d: f64 = 0f64;
let mut l42f: f32 = 0f32;
let mut l4d: f64 = 0f64;
let mut l6d: f64 = 0f64;
let mut l8d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s0a.clone())])?.d();
l4d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s0a.clone())])?.d();
l6d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s0a.clone())])?.d();
l8d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s0a.clone())])?.d();
l10d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s0a.clone())])?.d();
l12d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s0a.clone())])?.d();
l14d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s0a.clone())])?.d();
l16d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s0a.clone())])?.d();
l18d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m02", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l20d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m10", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m11", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m12", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l22d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m20", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m21", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix3dc", "m22", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l24d = s0d;
s0d = l2d;
s1d = l20d;
s0d = s0d * s1d;
l2d = s0d;
s0d = l4d;
s1d = l20d;
s0d = s0d * s1d;
l4d = s0d;
s0d = l6d;
s1d = l20d;
s0d = s0d * s1d;
l6d = s0d;
s0d = l8d;
s1d = l22d;
s0d = s0d * s1d;
l8d = s0d;
s0d = l10d;
s1d = l22d;
s0d = s0d * s1d;
l10d = s0d;
s0d = l12d;
s1d = l22d;
s0d = s0d * s1d;
l12d = s0d;
s0d = l14d;
s1d = l24d;
s0d = s0d * s1d;
l14d = s0d;
s0d = l16d;
s1d = l24d;
s0d = s0d * s1d;
l16d = s0d;
s0d = l18d;
s1d = l24d;
s0d = s0d * s1d;
l18d = s0d;
s0d = f64::from_bits(0x3f1a36e2eb1c432d);
l26d = s0d;
s0d = f64::from_bits(0x3f50624dd2f1a9fc);
l28d = s0d;
s0d = l8d;
s1d = l4d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 294; continue 'run;
}
294 => {
s0d = l14d;
s1d = l6d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 308; continue 'run;
}
308 => {
s0d = l16d;
s1d = l12d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 322; continue 'run;
}
322 => {
s0d = l8d;
s1d = l4d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 336; continue 'run;
}
336 => {
s0d = l14d;
s1d = l6d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 350; continue 'run;
}
350 => {
s0d = l16d;
s1d = l12d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 364; continue 'run;
}
364 => {
s0d = l2d;
s1d = l10d;
s0d = s0d + s1d;
s1d = l18d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4008000000000000);
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 384; continue 'run;
}
384 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
406 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x40490fdb);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0d = l2d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l30d = s0d;
s0d = l10d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l32d = s0d;
s0d = l18d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l34d = s0d;
s0d = l8d;
s1d = l4d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l36d = s0d;
s0d = l14d;
s1d = l6d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l38d = s0d;
s0d = l16d;
s1d = l12d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l40d = s0d;
s0d = l30d;
s1d = l32d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 533; continue 'run; }
pc = 482; continue 'run;
}
482 => {
s0d = l30d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 533; continue 'run; }
pc = 490; continue 'run;
}
490 => {
s0a = l0a.clone();
s1d = l30d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l36d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l38d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
533 => {
s0d = l32d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 584; continue 'run; }
pc = 541; continue 'run;
}
541 => {
s0a = l0a.clone();
s1d = l32d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l36d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l40d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
584 => {
s0a = l0a.clone();
s1d = l34d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l38d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l40d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
624 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
626 => {
s0d = l12d;
s1d = l16d;
s0d = s0d - s1d;
s1d = l12d;
s2d = l16d;
s1d = s1d - s2d;
s0d = s0d * s1d;
s1d = l14d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l14d;
s3d = l6d;
s2d = s2d - s3d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l4d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l4d;
s3d = l8d;
s2d = s2d - s3d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l30d = s0d;
s0a = l0a.clone();
s1d = l2d;
s2d = l10d;
s1d = s1d + s2d;
s2d = l18d;
s1d = s1d + s2d;
s2d = f64::from_bits(0x3ff0000000000000);
s1d = s1d - s2d;
s2d = f64::from_bits(0x4000000000000000);
s1d = s1d / s2d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m22"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l12d;
s2d = l16d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l14d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l4d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
l2f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s0a.clone())])?.f();
l6f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s0a.clone())])?.f();
l7f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
l8f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s0a.clone())])?.f();
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s0a.clone())])?.f();
l10f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l11f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l12f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l13f = s0f;
s0f = l2f;
s1f = l11f;
s0f = s0f * s1f;
l2f = s0f;
s0f = l3f;
s1f = l11f;
s0f = s0f * s1f;
l3f = s0f;
s0f = l4f;
s1f = l11f;
s0f = s0f * s1f;
l4f = s0f;
s0f = l5f;
s1f = l12f;
s0f = s0f * s1f;
l5f = s0f;
s0f = l6f;
s1f = l12f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l7f;
s1f = l12f;
s0f = s0f * s1f;
l7f = s0f;
s0f = l8f;
s1f = l13f;
s0f = s0f * s1f;
l8f = s0f;
s0f = l9f;
s1f = l13f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l10f;
s1f = l13f;
s0f = s0f * s1f;
l10f = s0f;
s0f = f32::from_bits(0x38d1b717);
l14f = s0f;
s0f = f32::from_bits(0x3a83126f);
l15f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 288; continue 'run;
}
288 => {
s0f = l8f;
s1f = l4f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 302; continue 'run;
}
302 => {
s0f = l9f;
s1f = l7f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 316; continue 'run;
}
316 => {
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 329; continue 'run;
}
329 => {
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 343; continue 'run;
}
343 => {
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 357; continue 'run;
}
357 => {
s0f = l2f;
s1f = l6f;
s0f = s0f + s1f;
s1f = l10f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40400000);
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 376; continue 'run;
}
376 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
398 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x40490fdb);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0f = l2f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l16f = s0f;
s0f = l6f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l17f = s0f;
s0f = l10f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l18f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l19f = s0f;
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l20f = s0f;
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l21f = s0f;
s0f = l16f;
s1f = l17f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 464; continue 'run;
}
464 => {
s0f = l16f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 472; continue 'run;
}
472 => {
s0a = l0a.clone();
s1f = l16f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
510 => {
s0f = l17f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 556; continue 'run; }
pc = 518; continue 'run;
}
518 => {
s0a = l0a.clone();
s1f = l17f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
556 => {
s0a = l0a.clone();
s1f = l18f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
591 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
593 => {
s0f = l7f;
s1f = l9f;
s0f = s0f - s1f;
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l8f;
s3f = l4f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l3f;
s3f = l5f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l16f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f - s2f;
s2f = f32::from_bits(0x40000000);
s1f = s1f / s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
l2f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
l5f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s0a.clone())])?.f();
l6f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s0a.clone())])?.f();
l7f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
l8f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s0a.clone())])?.f();
l9f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s0a.clone())])?.f();
l10f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l11f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l12f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4x3fc", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l13f = s0f;
s0f = l2f;
s1f = l11f;
s0f = s0f * s1f;
l2f = s0f;
s0f = l3f;
s1f = l11f;
s0f = s0f * s1f;
l3f = s0f;
s0f = l4f;
s1f = l11f;
s0f = s0f * s1f;
l4f = s0f;
s0f = l5f;
s1f = l12f;
s0f = s0f * s1f;
l5f = s0f;
s0f = l6f;
s1f = l12f;
s0f = s0f * s1f;
l6f = s0f;
s0f = l7f;
s1f = l12f;
s0f = s0f * s1f;
l7f = s0f;
s0f = l8f;
s1f = l13f;
s0f = s0f * s1f;
l8f = s0f;
s0f = l9f;
s1f = l13f;
s0f = s0f * s1f;
l9f = s0f;
s0f = l10f;
s1f = l13f;
s0f = s0f * s1f;
l10f = s0f;
s0f = f32::from_bits(0x38d1b717);
l14f = s0f;
s0f = f32::from_bits(0x3a83126f);
l15f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 288; continue 'run;
}
288 => {
s0f = l8f;
s1f = l4f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 302; continue 'run;
}
302 => {
s0f = l9f;
s1f = l7f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l14f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 593; continue 'run; }
pc = 316; continue 'run;
}
316 => {
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 329; continue 'run;
}
329 => {
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 343; continue 'run;
}
343 => {
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 357; continue 'run;
}
357 => {
s0f = l2f;
s1f = l6f;
s0f = s0f + s1f;
s1f = l10f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40400000);
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m31"), &[Value::F(s0f)]))?.f();
s1f = l15f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 398; continue 'run; }
pc = 376; continue 'run;
}
376 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
398 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x40490fdb);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0f = l2f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l16f = s0f;
s0f = l6f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l17f = s0f;
s0f = l10f;
s1f = f32::from_bits(0x3f800000);
s0f = s0f + s1f;
s1f = f32::from_bits(0x40000000);
s0f = s0f / s1f;
l18f = s0f;
s0f = l5f;
s1f = l3f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l19f = s0f;
s0f = l8f;
s1f = l4f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l20f = s0f;
s0f = l9f;
s1f = l7f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x40800000);
s0f = s0f / s1f;
l21f = s0f;
s0f = l16f;
s1f = l17f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 464; continue 'run;
}
464 => {
s0f = l16f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 510; continue 'run; }
pc = 472; continue 'run;
}
472 => {
s0a = l0a.clone();
s1f = l16f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
510 => {
s0f = l17f;
s1f = l18f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 556; continue 'run; }
pc = 518; continue 'run;
}
518 => {
s0a = l0a.clone();
s1f = l17f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l19f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
556 => {
s0a = l0a.clone();
s1f = l18f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m13"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s0f = s0f / s1f;
l22f = s0f;
s0a = l0a.clone();
s1f = l20f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l21f;
s2f = l22f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
pc = 591; continue 'run;
}
591 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
593 => {
s0f = l7f;
s1f = l9f;
s0f = s0f - s1f;
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l8f;
s3f = l4f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l3f;
s3f = l5f;
s2f = s2f - s3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l16f = s0f;
s0a = l0a.clone();
s1f = l2f;
s2f = l6f;
s1f = s1f + s2f;
s2f = l10f;
s1f = s1f + s2f;
s2f = f32::from_bits(0x3f800000);
s1f = s1f - s2f;
s2f = f32::from_bits(0x40000000);
s1f = s1f / s2f;
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m21"), &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l7f;
s2f = l9f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l8f;
s2f = l4f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l3f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l16f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10d: f64 = 0f64;
let mut l12d: f64 = 0f64;
let mut l14d: f64 = 0f64;
let mut l16d: f64 = 0f64;
let mut l18d: f64 = 0f64;
let mut l1a: Ref = None;
let mut l20d: f64 = 0f64;
let mut l22d: f64 = 0f64;
let mut l24d: f64 = 0f64;
let mut l26d: f64 = 0f64;
let mut l28d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l30d: f64 = 0f64;
let mut l32d: f64 = 0f64;
let mut l34d: f64 = 0f64;
let mut l36d: f64 = 0f64;
let mut l38d: f64 = 0f64;
let mut l40d: f64 = 0f64;
let mut l42f: f32 = 0f32;
let mut l4d: f64 = 0f64;
let mut l6d: f64 = 0f64;
let mut l8d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s0a.clone())])?.d();
l4d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s0a.clone())])?.d();
l6d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s0a.clone())])?.d();
l8d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s0a.clone())])?.d();
l10d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s0a.clone())])?.d();
l12d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s0a.clone())])?.d();
l14d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s0a.clone())])?.d();
l16d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s0a.clone())])?.d();
l18d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m00", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m01", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m02", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l20d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m10", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m11", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m12", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l22d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m20", "()D", &[Value::R(s1a.clone())])?.d();
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m21", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l1a.clone();
s2d = rt.invoke(Call::Interface, "org/joml/Matrix4dc", "m22", "()D", &[Value::R(s2a.clone())])?.d();
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l24d = s0d;
s0d = l2d;
s1d = l20d;
s0d = s0d * s1d;
l2d = s0d;
s0d = l4d;
s1d = l20d;
s0d = s0d * s1d;
l4d = s0d;
s0d = l6d;
s1d = l20d;
s0d = s0d * s1d;
l6d = s0d;
s0d = l8d;
s1d = l22d;
s0d = s0d * s1d;
l8d = s0d;
s0d = l10d;
s1d = l22d;
s0d = s0d * s1d;
l10d = s0d;
s0d = l12d;
s1d = l22d;
s0d = s0d * s1d;
l12d = s0d;
s0d = l14d;
s1d = l24d;
s0d = s0d * s1d;
l14d = s0d;
s0d = l16d;
s1d = l24d;
s0d = s0d * s1d;
l16d = s0d;
s0d = l18d;
s1d = l24d;
s0d = s0d * s1d;
l18d = s0d;
s0d = f64::from_bits(0x3f1a36e2eb1c432d);
l26d = s0d;
s0d = f64::from_bits(0x3f50624dd2f1a9fc);
l28d = s0d;
s0d = l8d;
s1d = l4d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 294; continue 'run;
}
294 => {
s0d = l14d;
s1d = l6d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 308; continue 'run;
}
308 => {
s0d = l16d;
s1d = l12d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 626; continue 'run; }
pc = 322; continue 'run;
}
322 => {
s0d = l8d;
s1d = l4d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 336; continue 'run;
}
336 => {
s0d = l14d;
s1d = l6d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 350; continue 'run;
}
350 => {
s0d = l16d;
s1d = l12d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 364; continue 'run;
}
364 => {
s0d = l2d;
s1d = l10d;
s0d = s0d + s1d;
s1d = l18d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4008000000000000);
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 406; continue 'run; }
pc = 384; continue 'run;
}
384 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x3f800000);
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
406 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x40490fdb);
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0d = l2d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l30d = s0d;
s0d = l10d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l32d = s0d;
s0d = l18d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s1d = f64::from_bits(0x4000000000000000);
s0d = s0d / s1d;
l34d = s0d;
s0d = l8d;
s1d = l4d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l36d = s0d;
s0d = l14d;
s1d = l6d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l38d = s0d;
s0d = l16d;
s1d = l12d;
s0d = s0d + s1d;
s1d = f64::from_bits(0x4010000000000000);
s0d = s0d / s1d;
l40d = s0d;
s0d = l30d;
s1d = l32d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 533; continue 'run; }
pc = 482; continue 'run;
}
482 => {
s0d = l30d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 533; continue 'run; }
pc = 490; continue 'run;
}
490 => {
s0a = l0a.clone();
s1d = l30d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l36d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l38d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
533 => {
s0d = l32d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 584; continue 'run; }
pc = 541; continue 'run;
}
541 => {
s0a = l0a.clone();
s1d = l32d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l36d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l40d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
584 => {
s0a = l0a.clone();
s1d = l34d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s0f = s0f / s1f;
l42f = s0f;
s0a = l0a.clone();
s1d = l38d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l40d;
s2f = l42f;
s2d = s2f as f64;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
pc = 624; continue 'run;
}
624 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
626 => {
s0d = l12d;
s1d = l16d;
s0d = s0d - s1d;
s1d = l12d;
s2d = l16d;
s1d = s1d - s2d;
s0d = s0d * s1d;
s1d = l14d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l14d;
s3d = l6d;
s2d = s2d - s3d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s1d = l4d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l4d;
s3d = l8d;
s2d = s2d - s3d;
s1d = s1d * s2d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m16"), &[Value::D(s0d)]))?.d();
l30d = s0d;
s0a = l0a.clone();
s1d = l2d;
s2d = l10d;
s1d = s1d + s2d;
s2d = l18d;
s1d = s1d + s2d;
s2d = f64::from_bits(0x3ff0000000000000);
s1d = s1d - s2d;
s2d = f64::from_bits(0x4000000000000000);
s1d = s1d / s2d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m22"), &[Value::D(s1d)]))?.d();
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l12d;
s2d = l16d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l14d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l4d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
s1f = s1d as f32;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Quaterniond", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaterniond;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix3f", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4d", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix3d", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix3d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4d", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4f", "set", "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
return Ok(Value::Void);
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
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m15"), &[Value::F(s0f)]))?.f();
l1f = s0f;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/AxisAngle4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f + s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 34; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s1f = f32::from_bits(0x40c90fdb);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s2a)?.f();
s3f = f32::from_bits(0x40c90fdb);
s2f = s2f % s3f;
s1f = s1f + s2f;
pc = 38; continue 'run;
}
34 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
pc = 38; continue 'run;
}
38 => {
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
rt.put_field("org/joml/AxisAngle4f", "angle", &s0a, Value::F(s1f))?;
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
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4f", "transform", "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
l3d = s0d;
s0d = l3d;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m12"), &[Value::D(s0d), Value::D(s1d)]))?.d();
l5d = s0d;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l7f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
s2d = l5d;
s1d = s1d * s2d;
s2d = l3d;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s3f = s3f - s4f;
s3d = s3f as f64;
s2d = s2d * s3d;
s1d = s1d + s2d;
s2d = f64::from_bits(0x3ff0000000000000);
s3d = l5d;
s2d = s2d - s3d;
s3f = l7f;
s3d = s3f as f64;
s2d = s2d * s3d;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s3a)?.f();
s3d = s3f as f64;
s2d = s2d * s3d;
s1d = s1d + s2d;
s1f = s1d as f32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s2d = s2f as f64;
s3d = l5d;
s2d = s2d * s3d;
s3d = l3d;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s5f = s5f * s6f;
s4f = s4f - s5f;
s4d = s4f as f64;
s3d = s3d * s4d;
s2d = s2d + s3d;
s3d = f64::from_bits(0x3ff0000000000000);
s4d = l5d;
s3d = s3d - s4d;
s4f = l7f;
s4d = s4f as f64;
s3d = s3d * s4d;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s4a)?.f();
s4d = s4f as f64;
s3d = s3d * s4d;
s2d = s2d + s3d;
s2f = s2d as f32;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s3d = s3f as f64;
s4d = l5d;
s3d = s3d * s4d;
s4d = l3d;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s6a.clone())])?.f();
s5f = s5f * s6f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s7a.clone())])?.f();
s6f = s6f * s7f;
s5f = s5f - s6f;
s5d = s5f as f64;
s4d = s4d * s5d;
s3d = s3d + s4d;
s4d = f64::from_bits(0x3ff0000000000000);
s5d = l5d;
s4d = s4d - s5d;
s5f = l7f;
s5d = s5f as f64;
s4d = s4d * s5d;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s5a)?.f();
s5d = s5f as f64;
s4d = s4d * s5d;
s3d = s3d + s4d;
s3f = s3d as f32;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector3f", "set", "(FFF)Lorg/joml/Vector3f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
s0a = l2a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4f", "transform", "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m6"), &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
l3d = s0d;
s0d = l3d;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m12"), &[Value::D(s0d), Value::D(s1d)]))?.d();
l5d = s0d;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l7f = s0f;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
s2d = l5d;
s1d = s1d * s2d;
s2d = l3d;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s4a.clone())])?.f();
s3f = s3f * s4f;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s3f = s3f - s4f;
s3d = s3f as f64;
s2d = s2d * s3d;
s1d = s1d + s2d;
s2d = f64::from_bits(0x3ff0000000000000);
s3d = l5d;
s2d = s2d - s3d;
s3f = l7f;
s3d = s3f as f64;
s2d = s2d * s3d;
s3a = l0a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s3a)?.f();
s3d = s3f as f64;
s2d = s2d * s3d;
s1d = s1d + s2d;
s1f = s1d as f32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s2d = s2f as f64;
s3d = l5d;
s2d = s2d * s3d;
s3d = l3d;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s5a.clone())])?.f();
s4f = s4f * s5f;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s6a.clone())])?.f();
s5f = s5f * s6f;
s4f = s4f - s5f;
s4d = s4f as f64;
s3d = s3d * s4d;
s2d = s2d + s3d;
s3d = f64::from_bits(0x3ff0000000000000);
s4d = l5d;
s3d = s3d - s4d;
s4f = l7f;
s4d = s4f as f64;
s3d = s3d * s4d;
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s4a)?.f();
s4d = s4f as f64;
s3d = s3d * s4d;
s2d = s2d + s3d;
s2f = s2d as f32;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s3d = s3f as f64;
s4d = l5d;
s3d = s3d * s4d;
s4d = l3d;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s5a)?.f();
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s6a.clone())])?.f();
s5f = s5f * s6f;
s6a = l0a.clone();
s6f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s6a)?.f();
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s7a.clone())])?.f();
s6f = s6f * s7f;
s5f = s5f - s6f;
s5d = s5f as f64;
s4d = s4d * s5d;
s3d = s3d + s4d;
s4d = f64::from_bits(0x3ff0000000000000);
s5d = l5d;
s4d = s4d - s5d;
s5f = l7f;
s5d = s5f as f64;
s4d = s4d * s5d;
s5a = l0a.clone();
s5f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s5a)?.f();
s5d = s5f as f64;
s4d = s4d * s5d;
s3d = s3d + s4d;
s3f = s3d as f32;
s4a = l2a.clone();
s4f = rt.get_field("org/joml/Vector4f", "w", "F", &s4a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/AxisAngle4f", "toString", "(Ljava/text/NumberFormat;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m12"), &[Value::R(s0a.clone())]))?.r();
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
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c62::m13"), &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" <| "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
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

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 31i32;
l1i = s0i;
s0i = 1i32;
l2i = s0i;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0d = s0f as f64;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 28; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0f = f32::from_bits(0x40c90fdb);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
s0f = s0f + s1f;
pc = 32; continue 'run;
}
28 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
pc = 32; continue 'run;
}
32 => {
s1f = f32::from_bits(0x40c90fdb);
s0f = s0f % s1f;
l3f = s0f;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1f = l3f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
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

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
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
s0a = rt.check_cast(s0a.take(), "org/joml/AxisAngle4f")?;
l2a = s0a.take();
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0d = s0f as f64;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 54; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0f = f32::from_bits(0x40c90fdb);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
s0f = s0f + s1f;
pc = 58; continue 'run;
}
54 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
pc = 58; continue 'run;
}
58 => {
s1f = f32::from_bits(0x40c90fdb);
s0f = s0f % s1f;
l3f = s0f;
s0a = l2a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0d = s0f as f64;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 85; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0f = f32::from_bits(0x40c90fdb);
s1a = l2a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f % s2f;
s0f = s0f + s1f;
pc = 89; continue 'run;
}
85 => {
s0a = l2a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
pc = 89; continue 'run;
}
89 => {
s1f = f32::from_bits(0x40c90fdb);
s0f = s0f % s1f;
l4f = s0f;
s0f = l3f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l4f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 108; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
108 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 127; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
127 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 146; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
146 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 165; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
165 => {
s0i = 1i32;
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/AxisAngle4f",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaternionfc;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FFFF)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FLorg/joml/Vector3fc;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FFFF)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FLorg/joml/Vector3fc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(F)Lorg/joml/AxisAngle4f;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "angle", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
