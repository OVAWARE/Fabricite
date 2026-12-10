#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s2a)?.f();
s2d = s2f as f64;
s3a = l1a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
s4d = s4f as f64;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaterniond", "setAngleAxis", "(DDDD)Lorg/joml/Quaterniond;", &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut l7d: f64 = 0f64;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1d: f64 = 0f64;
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
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m7, &[Value::D(s0d)]))?.d();
l9d = s0d;
s0a = l0a.clone();
s1d = l3d;
s2d = l9d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l5d;
s2d = l9d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l7d;
s2d = l9d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l9d;
s2d = l1d;
s3d = f64::from_bits(0x3fe0000000000000);
s2d = s2d * s3d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m12, &[Value::D(s1d), Value::D(s2d)]))?.d();
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m16, &[Value::D(s0d)]))?.d();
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
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m16, &[Value::D(s0d)]))?.d();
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
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m16, &[Value::D(s0d)]))?.d();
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
rt.enter(crate::m10_library_joml::c107::m62, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0i < 0 { pc = 81; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0d = l21d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m14, &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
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
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l13d;
s2d = l5d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l3d;
s2d = l7d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
pc = 310; continue 'run;
}
81 => {
s0d = l1d;
s1d = l9d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 165; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0d = l1d;
s1d = l17d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 165; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0d = l1d;
s1d = l9d;
s2d = l17d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m14, &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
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
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l5d;
s2d = l13d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l11d;
s2d = l15d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
pc = 310; continue 'run;
}
165 => {
s0d = l9d;
s1d = l17d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 243; continue 'run; }
pc = 173; continue 'run;
}
173 => {
s0d = l9d;
s1d = l17d;
s2d = l1d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m14, &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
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
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l7d;
s2d = l3d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l13d;
s2d = l5d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
pc = 310; continue 'run;
}
243 => {
s0d = l17d;
s1d = l1d;
s2d = l9d;
s1d = s1d + s2d;
s0d = s0d - s1d;
s1d = f64::from_bits(0x3ff0000000000000);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m14, &[Value::D(s0d)]))?.d();
l19d = s0d;
s0a = l0a.clone();
s1d = l19d;
s2d = f64::from_bits(0x3fe0000000000000);
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "z", &s0a, Value::D(s1d))?;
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
rt.put_field("org/joml/Quaterniond", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l15d;
s2d = l11d;
s1d = s1d + s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l3d;
s2d = l7d;
s1d = s1d - s2d;
s2d = l19d;
s1d = s1d * s2d;
rt.put_field("org/joml/Quaterniond", "w", &s0a, Value::D(s1d))?;
pc = 310; continue 'run;
}
310 => {
return Ok(Value::Void);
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
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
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
s1d = s1f as f64;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s2d = s2f as f64;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s4d = s4f as f64;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s5d = s5f as f64;
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s6d = s6f as f64;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s7d = s7f as f64;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s8d = s8f as f64;
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
s9d = s9f as f64;
rt.enter(crate::m10_library_joml::c107::m61, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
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
s1d = s1f as f64;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s2d = s2f as f64;
s3a = l1a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s3d = s3f as f64;
s4a = l1a.clone();
s4f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s4a.clone())])?.f();
s4d = s4f as f64;
s5a = l1a.clone();
s5f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s5a.clone())])?.f();
s5d = s5f as f64;
s6a = l1a.clone();
s6f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s6a.clone())])?.f();
s6d = s6f as f64;
s7a = l1a.clone();
s7f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s7a.clone())])?.f();
s7d = s7f as f64;
s8a = l1a.clone();
s8f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s8a.clone())])?.f();
s8d = s8f as f64;
s9a = l1a.clone();
s9f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s9a.clone())])?.f();
s9d = s9f as f64;
rt.enter(crate::m10_library_joml::c107::m62, &[Value::R(s0a.clone()), Value::D(s1d), Value::D(s2d), Value::D(s3d), Value::D(s4d), Value::D(s5d), Value::D(s6d), Value::D(s7d), Value::D(s8d), Value::D(s9d)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Quaterniond",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Quaterniondc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDDD)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([D)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaterniondc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaternionfc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "z", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "w", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(Lorg/joml/Quaterniondc;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angle", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([D)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([DI)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([DI)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/DoubleBuffer;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/DoubleBuffer;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAngleAxis", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAngleAxis", descriptor: "(DLorg/joml/Vector3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(DDDDDDDDD)V", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(DDDDDDDDD)V", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/Quaterniond;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromUnnormalized", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromNormalized", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleRad", descriptor: "(Lorg/joml/Vector3dc;D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleRad", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleDeg", descriptor: "(Lorg/joml/Vector3dc;D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAngleDeg", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "premul", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveX", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveX", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveY", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveY", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPositiveZ", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnitPositiveZ", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(DDDLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverse", descriptor: "(DDDLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(Lorg/joml/Vector4fc;Lorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformUnit", descriptor: "(DDDLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformInverseUnit", descriptor: "(DDDLorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "()Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugate", descriptor: "()Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugate", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "()Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationXYZ", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZYX", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationYXZ", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "(Lorg/joml/Quaterniondc;D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "(Lorg/joml/Quaterniondc;DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "slerp", descriptor: "([Lorg/joml/Quaterniond;[DLorg/joml/Quaterniond;)Lorg/joml/Quaterniondc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integrate", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integrate", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "(Lorg/joml/Quaterniondc;D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "(Lorg/joml/Quaterniondc;DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerp", descriptor: "([Lorg/joml/Quaterniond;[DLorg/joml/Quaterniond;)Lorg/joml/Quaterniondc;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "(Lorg/joml/Quaterniondc;DDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "(Lorg/joml/Quaterniondc;DD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nlerpIterative", descriptor: "([Lorg/joml/Quaterniondc;[DDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(DDDDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(DDDDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(DDDDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTo", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(DDDDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAxis", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAxis", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationX", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationY", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZ", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(DDDDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTo", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(D)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(DLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(DDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(DDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(DDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(DDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesXYZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZYX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZXY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesYXZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(DDDDLorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(DLorg/joml/Vector3dc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(DLorg/joml/Vector3dc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAxis", descriptor: "(DDDD)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugateBy", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "conjugateBy", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Quaterniondc;D)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(DDDD)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(32)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "w", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
