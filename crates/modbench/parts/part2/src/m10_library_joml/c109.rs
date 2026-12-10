#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l10d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut l6d: f64 = 0f64;
let mut l8d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = f64::from_bits(0x3fd45f306dc9c883);
s0d = s0d * s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "rint", "(D)D", &[Value::D(s0d)])?.d();
l2d = s0d;
s0d = l0d;
s1d = l2d;
s2d = f64::from_bits(0x400921fb54442d18);
s1d = s1d * s2d;
s0d = s0d - s1d;
l4d = s0d;
s0i = 1i32;
s1i = 2i32;
s2d = l2d;
s2i = s2d as i32;
s3i = 1i32;
s2i = s2i & s3i;
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_sub(s1i);
s0d = s0i as f64;
l6d = s0d;
s0d = l4d;
s1d = l4d;
s0d = s0d * s1d;
l8d = s0d;
s0d = l6d;
s1d = l4d;
s0d = s0d * s1d;
l4d = s0d;
s0d = rt.get_static("org/joml/Math", "k7", "D")?.d();
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k6", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k5", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k4", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k3", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k2", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l10d;
s1d = l8d;
s0d = s0d * s1d;
s1d = rt.get_static("org/joml/Math", "k1", "D")?.d();
s0d = s0d + s1d;
l10d = s0d;
s0d = l4d;
s1d = l4d;
s2d = l8d;
s1d = s1d * s2d;
s2d = l10d;
s1d = s1d * s2d;
s0d = s0d + s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2i: i32 = 0i32;
let mut l3f: f32 = 0f32;
let mut l4i: i32 = 0i32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s1f = rt.get_static("org/joml/Math", "lookupSizeOverPi2", "F")?.f();
s0f = s0f * s1f;
l1f = s0f;
s0f = l1f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
l2i = s0i;
s0f = l1f;
s1i = l2i;
s1f = s1i as f32;
s0f = s0f - s1f;
l3f = s0f;
s0i = l2i;
s1i = rt.get_static("org/joml/Math", "lookupTableSizeMinus1", "I")?.i();
s0i = s0i & s1i;
l4i = s0i;
s0a = rt.get_static("org/joml/Math", "sinTable", "[F")?.r();
s1i = l4i;
s0f = rt.array_load(&s0a, s1i)?.f();
l5f = s0f;
s0a = rt.get_static("org/joml/Math", "sinTable", "[F")?.r();
s1i = l4i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
l6f = s0f;
s0f = l5f;
s1f = l6f;
s2f = l5f;
s1f = s1f - s2f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = rt.get_static("org/joml/Options", "SIN_LOOKUP", "Z")?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0f = l0f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m5, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
17 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m4, &[Value::D(s0d)]))?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
24 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "sin", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = rt.get_static("org/joml/Options", "SIN_LOOKUP", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0d = l0d;
s0f = s0d as f32;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m5, &[Value::F(s0f)]))?.f();
s0d = s0f as f64;
return Ok(Value::D(s0d));
}
19 => {
s0d = l0d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m4, &[Value::D(s0d)]))?.d();
return Ok(Value::D(s0d));
}
24 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "sin", "(D)D", &[Value::D(s0d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l1f;
s1f = f32::from_bits(0x3fc90fdb);
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m6, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
14 => {
s0f = l0f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m11, &[Value::F(s0f), Value::F(s1f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1f = l0f;
s2f = l0f;
s1f = s1f * s2f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l1f;
s1f = f32::from_bits(0x3fc90fdb);
s0f = s0f + s1f;
l3f = s0f;
s0f = l3f;
s1f = l3f;
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f / s2f;
s1i = s1f as i32;
s1f = s1i as f32;
s2f = f32::from_bits(0x40c90fdb);
s1f = s1f * s2f;
s0f = s0f - s1f;
l4f = s0f;
s0f = l4f;
s0d = s0f as f64;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 42; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0f = f32::from_bits(0x40c90fdb);
s1f = l4f;
s0f = s0f + s1f;
l4f = s0f;
pc = 42; continue 'run;
}
42 => {
s0f = l4f;
s1f = f32::from_bits(0x40490fdb);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 53; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0f = l2f;
s0f = -s0f;
return Ok(Value::F(s0f));
}
53 => {
s0f = l2f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut l6d: f64 = 0f64;
let mut l8d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
    l2d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l2d;
s1d = f64::from_bits(0x3ff921fb54442d18);
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m7, &[Value::D(s0d)]))?.d();
return Ok(Value::D(s0d));
}
15 => {
s0d = f64::from_bits(0x3ff0000000000000);
s1d = l0d;
s2d = l0d;
s1d = s1d * s2d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m14, &[Value::D(s0d)]))?.d();
l4d = s0d;
s0d = l2d;
s1d = f64::from_bits(0x3ff921fb54442d18);
s0d = s0d + s1d;
l6d = s0d;
s0d = l6d;
s1d = l6d;
s2d = f64::from_bits(0x401921fb54442d18);
s1d = s1d / s2d;
s1i = s1d as i32;
s1d = s1i as f64;
s2d = f64::from_bits(0x401921fb54442d18);
s1d = s1d * s2d;
s0d = s0d - s1d;
l8d = s0d;
s0d = l8d;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 64; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0d = f64::from_bits(0x401921fb54442d18);
s1d = l8d;
s0d = s0d + s1d;
l8d = s0d;
pc = 64; continue 'run;
}
64 => {
s0d = l8d;
s1d = f64::from_bits(0x400921fb54442d18);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 77; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0d = l4d;
s0d = -s0d;
return Ok(Value::D(s0d));
}
77 => {
s0d = l4d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s0d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1f = l0f;
s1d = s1f as f64;
s1d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s1d)])?.d();
s1f = s1d as f32;
s0f = s0f / s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = f64::from_bits(0x3ff0000000000000);
s1d = l0d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s1d)])?.d();
s0d = s0d / s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "tan", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "acos", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "acos", "(D)D", &[Value::D(s0d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = f32::from_bits(0xbf800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 10; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0f = f32::from_bits(0x40490fdb);
return Ok(Value::F(s0f));
}
10 => {
s0f = l0f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0f = f32::from_bits(0x0);
return Ok(Value::F(s0f));
}
18 => {
s0f = l0f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m19, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = f64::from_bits(0xbff0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0d = f64::from_bits(0x400921fb54442d18);
return Ok(Value::D(s0d));
}
12 => {
s0d = l0d;
s1d = f64::from_bits(0x3ff0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 20; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0d = f64::from_bits(0x0);
return Ok(Value::D(s0d));
}
20 => {
s0d = l0d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m20, &[Value::D(s0d)]))?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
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
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 10; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l1f;
pc = 12; continue 'run;
}
10 => {
s0f = l1f;
s0f = -s0f;
pc = 12; continue 'run;
}
12 => {
l2f = s0f;
s0f = l0f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0f = l0f;
pc = 25; continue 'run;
}
23 => {
s0f = l0f;
s0f = -s0f;
pc = 25; continue 'run;
}
25 => {
l3f = s0f;
s0f = l3f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 38; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0f = l2f;
s1f = l3f;
s0f = s0f / s1f;
pc = 41; continue 'run;
}
38 => {
s0f = l3f;
s1f = l2f;
s0f = s0f / s1f;
pc = 41; continue 'run;
}
41 => {
l4f = s0f;
s0f = l4f;
s1f = l4f;
s0f = s0f * s1f;
l5f = s0f;
s0f = f32::from_bits(0xbd3e7316);
s1f = l5f;
s2f = f32::from_bits(0x3e232344);
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l5f;
s2f = f32::from_bits(0xbea7be2c);
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
s1f = l5f;
s0f = s0f * s1f;
s1f = l4f;
s2f = l4f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.f();
l6f = s0f;
s0f = l3f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 91; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0f = f32::from_bits(0x3fc90fdb);
s1f = l6f;
s0f = s0f - s1f;
l6f = s0f;
pc = 91; continue 'run;
}
91 => {
s0f = l1f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 104; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0f = f32::from_bits(0x40490fdb);
s1f = l6f;
s0f = s0f - s1f;
l6f = s0f;
pc = 104; continue 'run;
}
104 => {
s0f = l0f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 115; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0f = l6f;
pc = 118; continue 'run;
}
115 => {
s0f = l6f;
s0f = -s0f;
pc = 118; continue 'run;
}
118 => {
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l0f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m24, &[Value::F(s0f), Value::F(s1f)]))?.f();
return Ok(Value::F(s0f));
}
12 => {
s0f = l0f;
s0d = s0f as f64;
s1f = l1f;
s1d = s1f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "atan2", "(DD)D", &[Value::D(s0d), Value::D(s1d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "asin", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = f32::from_bits(0xbf800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i > 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0f = f32::from_bits(0xbfc90fdb);
pc = 27; continue 'run;
}
12 => {
s0f = l0f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 23; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0f = f32::from_bits(0x3fc90fdb);
pc = 27; continue 'run;
}
23 => {
s0f = l0f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m27, &[Value::F(s0f)]))?.f();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0f = rt.invoke(Call::Static, "java/lang/Math", "abs", "(F)F", &[Value::F(s0f)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s0d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1i = 2147483647i32;
s0i = s0i & s1i;
s1i = 1065353216i32;
if s0i != s1i { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "toRadians", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0f = s0d as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.invoke(Call::Static, "java/lang/Math", "round", "(F)I", &[Value::F(s0f)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
s1f = f32::from_bits(0x7f7fffff);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i > 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 1i32;
pc = 16; continue 'run;
}
15 => {
s0i = 0i32;
pc = 16; continue 'run;
}
16 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Runtime", "HAS_Math_fma", "Z")?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l0f;
s1f = l1f;
s2f = l2f;
s0f = rt.invoke(Call::Static, "java/lang/Math", "fma", "(FFF)F", &[Value::F(s0f), Value::F(s1f), Value::F(s2f)])?.f();
return Ok(Value::F(s0f));
}
13 => {
s0f = l0f;
s1f = l1f;
s0f = s0f * s1f;
s1f = l2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s2d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
    l2d = args.get(1).map_or(0f64, |value| value.d());
    l4d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Runtime", "HAS_Math_fma", "Z")?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l0d;
s1d = l2d;
s2d = l4d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "fma", "(DDD)D", &[Value::D(s0d), Value::D(s1d), Value::D(s2d)])?.d();
return Ok(Value::D(s0d));
}
14 => {
s0d = l0d;
s1d = l2d;
s0d = s0d * s1d;
s1d = l4d;
s0d = s0d + s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 40, 1i32 => 43, 2i32 => 50, 3i32 => 67, 4i32 => 57, 5i32 => 62, _ => 72 }; continue 'run;
}
40 => {
s0f = l0f;
s0i = s0f as i32;
return Ok(Value::I(s0i));
}
43 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
50 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
57 => {
s0f = l0f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m74, &[Value::F(s0f)]))?.i();
return Ok(Value::I(s0i));
}
62 => {
s0f = l0f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m75, &[Value::F(s0f)]))?.i();
return Ok(Value::I(s0i));
}
67 => {
s0f = l0f;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m73, &[Value::F(s0f)]))?.i();
return Ok(Value::I(s0i));
}
72 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0d = args.get(0).map_or(0f64, |value| value.d());
    l2i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 40, 1i32 => 43, 2i32 => 49, 3i32 => 65, 4i32 => 55, 5i32 => 60, _ => 70 }; continue 'run;
}
40 => {
s0d = l0d;
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
43 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
49 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
55 => {
s0d = l0d;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m77, &[Value::D(s0d)]))?.i();
return Ok(Value::I(s0i));
}
60 => {
s0d = l0d;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m78, &[Value::D(s0d)]))?.i();
return Ok(Value::I(s0i));
}
65 => {
s0d = l0d;
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m76, &[Value::D(s0d)]))?.i();
return Ok(Value::I(s0i));
}
70 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "rint", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l0f;
s0d = s0f as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d - s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 29; continue 'run;
}
19 => {
s0f = l0f;
s0d = s0f as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 29; continue 'run;
}
29 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0f = l0f;
s0d = s0f as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 29; continue 'run;
}
19 => {
s0f = l0f;
s0d = s0f as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d - s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 29; continue 'run;
}
29 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "rint", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l0d;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d - s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 27; continue 'run;
}
18 => {
s0d = l0d;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l0d;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d + s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 27; continue 'run;
}
18 => {
s0d = l0d;
s1d = f64::from_bits(0x3fe0000000000000);
s0d = s0d - s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "SIN_LOOKUP_BITS", "I")?.i();
rt.put_static("org/joml/Math", "lookupBits", Value::I(s0i))?;
s0i = 1i32;
s1i = rt.get_static("org/joml/Math", "lookupBits", "I")?.i();
s0i = s0i.wrapping_shl(s1i as u32);
rt.put_static("org/joml/Math", "lookupTableSize", Value::I(s0i))?;
s0i = rt.get_static("org/joml/Math", "lookupTableSize", "I")?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
rt.put_static("org/joml/Math", "lookupTableSizeMinus1", Value::I(s0i))?;
s0i = rt.get_static("org/joml/Math", "lookupTableSize", "I")?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("org/joml/Math", "lookupTableSizeWithMargin", Value::I(s0i))?;
s0f = f32::from_bits(0x40c90fdb);
s1i = rt.get_static("org/joml/Math", "lookupTableSize", "I")?.i();
s1f = s1i as f32;
s0f = s0f / s1f;
rt.put_static("org/joml/Math", "pi2OverLookupSize", Value::F(s0f))?;
s0i = rt.get_static("org/joml/Math", "lookupTableSize", "I")?.i();
s0f = s0i as f32;
s1f = f32::from_bits(0x40c90fdb);
s0f = s0f / s1f;
rt.put_static("org/joml/Math", "lookupSizeOverPi2", Value::F(s0f))?;
s0i = rt.get_static("org/joml/Options", "FASTMATH", "Z")?.i();
if s0i == 0 { pc = 106; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0i = rt.get_static("org/joml/Options", "SIN_LOOKUP", "Z")?.i();
if s0i == 0 { pc = 106; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0i = rt.get_static("org/joml/Math", "lookupTableSizeWithMargin", "I")?.i();
s0a = rt.new_array(b'F', s0i)?;
rt.put_static("org/joml/Math", "sinTable", Value::R(s0a.clone()))?;
s0i = 0i32;
l0i = s0i;
pc = 72; continue 'run;
}
72 => {
s0i = l0i;
s1i = rt.get_static("org/joml/Math", "lookupTableSizeWithMargin", "I")?.i();
if s0i >= s1i { pc = 103; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0i = l0i;
s0f = s0i as f32;
s1f = rt.get_static("org/joml/Math", "pi2OverLookupSize", "F")?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l1d = s0d;
s0a = rt.get_static("org/joml/Math", "sinTable", "[F")?.r();
s1i = l0i;
s2d = l1d;
s2d = rt.invoke(Call::Static, "java/lang/Math", "sin", "(D)D", &[Value::D(s2d)])?.d();
s2f = s2d as f32;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
l0i = l0i.wrapping_add(1i32);
pc = 72; continue 'run;
}
103 => {
pc = 110; continue 'run;
}
106 => {
s0a = None;
rt.put_static("org/joml/Math", "sinTable", Value::R(s0a.clone()))?;
pc = 110; continue 'run;
}
110 => {
s0j = -4628199217061079772i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c1", Value::D(s0d))?;
s0j = 4575957461383582011i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c2", Value::D(s0d))?;
s0j = -4671919876300759001i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c3", Value::D(s0d))?;
s0j = 4523617214285661942i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c4", Value::D(s0d))?;
s0j = -4730215272828025532i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c5", Value::D(s0d))?;
s0j = 4460272573143870633i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c6", Value::D(s0d))?;
s0j = -4797767418267846529i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "c7", Value::D(s0d))?;
s0j = 4523227044276562163i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "s5", Value::D(s0d))?;
s0j = -4671934770969572232i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "s4", Value::D(s0d))?;
s0j = 4575957211482072852i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "s3", Value::D(s0d))?;
s0j = -4628199223918090387i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "s2", Value::D(s0d))?;
s0j = 4607182418589157889i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "s1", Value::D(s0d))?;
s0j = -4628199217061079959i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k1", Value::D(s0d))?;
s0j = 4575957461383549981i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k2", Value::D(s0d))?;
s0j = -4671919876307284301i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k3", Value::D(s0d))?;
s0j = 4523617213632129738i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k4", Value::D(s0d))?;
s0j = -4730215344060517252i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k5", Value::D(s0d))?;
s0j = 4460268259291226124i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k6", Value::D(s0d))?;
s0j = -4798040743777455072i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("org/joml/Math", "k7", Value::D(s0d))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Math",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin_theagentd_arith", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin_roquen_arith", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin_roquen_9", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin_roquen_newk", descriptor: "(D)D", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin_theagentd_lookup", descriptor: "(F)F", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin", descriptor: "(F)F", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin", descriptor: "(D)D", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cos", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cos", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cosFromSin", descriptor: "(FF)F", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cosFromSinInternal", descriptor: "(FF)F", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cosFromSin", descriptor: "(DD)D", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sqrt", descriptor: "(F)F", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sqrt", descriptor: "(D)D", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invsqrt", descriptor: "(F)F", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invsqrt", descriptor: "(D)D", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tan", descriptor: "(F)F", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tan", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "acos", descriptor: "(F)F", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "acos", descriptor: "(D)D", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeAcos", descriptor: "(F)F", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeAcos", descriptor: "(D)D", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fastAtan2", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fastAtan2", descriptor: "(FF)F", is_static: true, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atan2", descriptor: "(FF)F", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atan2", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asin", descriptor: "(F)F", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asin", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeAsin", descriptor: "(F)F", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeAsin", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(F)F", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(D)D", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absEqualsOne", descriptor: "(F)Z", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absEqualsOne", descriptor: "(D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(I)I", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(JJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(JJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(JJJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toRadians", descriptor: "(F)F", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toRadians", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toDegrees", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toDegrees", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(F)F", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(F)F", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "(F)I", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "exp", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "(D)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "(F)Z", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(FFF)F", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(DDD)D", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundUsing", descriptor: "(FI)I", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundUsing", descriptor: "(DI)I", is_static: true, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundLongUsing", descriptor: "(DI)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "biLerp", descriptor: "(FFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "biLerp", descriptor: "(DDDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "triLerp", descriptor: "(FFFFFFFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "triLerp", descriptor: "(DDDDDDDDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfEven", descriptor: "(F)I", is_static: true, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfDown", descriptor: "(F)I", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfUp", descriptor: "(F)I", is_static: true, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfEven", descriptor: "(D)I", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfDown", descriptor: "(D)I", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundHalfUp", descriptor: "(D)I", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundLongHalfEven", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundLongHalfDown", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundLongHalfUp", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "random", descriptor: "()D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "signum", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "signum", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "signum", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "signum", descriptor: "(J)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "PI", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x400921fb54442d18))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_TIMES_2", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x401921fb54442d18))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_f", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x40490fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_TIMES_2_f", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x40c90fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_OVER_2", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3ff921fb54442d18))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_OVER_2_f", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3fc90fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_OVER_4", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3fe921fb54442d18))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PI_OVER_4_f", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3f490fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ONE_OVER_PI", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3fd45f306dc9c883))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ONE_OVER_PI_f", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3ea2f983))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "lookupBits", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "lookupTableSize", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "lookupTableSizeMinus1", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "lookupTableSizeWithMargin", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "pi2OverLookupSize", descriptor: "F", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "lookupSizeOverPi2", descriptor: "F", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "sinTable", descriptor: "[F", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c1", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c2", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c3", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c4", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c5", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c6", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "c7", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "s5", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "s4", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "s3", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "s2", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "s1", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k1", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k2", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k3", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k4", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k5", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k6", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "k7", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
