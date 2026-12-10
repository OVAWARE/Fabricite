#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s1a)?.f();
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s1a)?.f();
s1d = s1f as f64;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { 1 };
if s1i >= 0 { pc = 54; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s1d = f64::from_bits(0x401921fb54442d18);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s2a)?.f();
s2d = s2f as f64;
s3d = f64::from_bits(0x401921fb54442d18);
s2d = s2d % s3d;
s1d = s1d + s2d;
pc = 59; continue 'run;
}
54 => {
s1a = l1a.clone();
s1f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s1a)?.f();
s1d = s1f as f64;
pc = 59; continue 'run;
}
59 => {
s2d = f64::from_bits(0x401921fb54442d18);
s1d = s1d % s2d;
rt.put_field("org/joml/AxisAngle4d", "angle", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l42d: f64 = 0f64;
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
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l2d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l4d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l6d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l8d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l10d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l12d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l14d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l16d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s0a.clone())])?.f();
s0d = s0f as f64;
l18d = s0d;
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
s0d = s0f as f64;
l20d = s0d;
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
s0d = s0f as f64;
l22d = s0d;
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
s0d = s0f as f64;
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
if s0i >= 0 { pc = 624; continue 'run; }
pc = 306; continue 'run;
}
306 => {
s0d = l14d;
s1d = l6d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 624; continue 'run; }
pc = 320; continue 'run;
}
320 => {
s0d = l16d;
s1d = l12d;
s0d = s0d - s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l26d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 624; continue 'run; }
pc = 334; continue 'run;
}
334 => {
s0d = l8d;
s1d = l4d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 418; continue 'run; }
pc = 348; continue 'run;
}
348 => {
s0d = l14d;
s1d = l6d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 418; continue 'run; }
pc = 362; continue 'run;
}
362 => {
s0d = l16d;
s1d = l12d;
s0d = s0d + s1d;
s0d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m32"), &[Value::D(s0d)]))?.d();
s1d = l28d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 418; continue 'run; }
pc = 376; continue 'run;
}
376 => {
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
if s0i >= 0 { pc = 418; continue 'run; }
pc = 396; continue 'run;
}
396 => {
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x3ff0000000000000);
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
rt.put_field("org/joml/AxisAngle4d", "angle", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
418 => {
s0a = l0a.clone();
s1d = f64::from_bits(0x400921fb54442d18);
rt.put_field("org/joml/AxisAngle4d", "angle", &s0a, Value::D(s1d))?;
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
if s0i <= 0 { pc = 541; continue 'run; }
pc = 495; continue 'run;
}
495 => {
s0d = l30d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 541; continue 'run; }
pc = 503; continue 'run;
}
503 => {
s0a = l0a.clone();
s1d = l30d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0d = f64::from_bits(0x3ff0000000000000);
s1a = l0a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "x", "D", &s1a)?.d();
s0d = s0d / s1d;
l42d = s0d;
s0a = l0a.clone();
s1d = l36d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l38d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
pc = 622; continue 'run;
}
541 => {
s0d = l32d;
s1d = l34d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i <= 0 { pc = 587; continue 'run; }
pc = 549; continue 'run;
}
549 => {
s0a = l0a.clone();
s1d = l32d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0d = f64::from_bits(0x3ff0000000000000);
s1a = l0a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "y", "D", &s1a)?.d();
s0d = s0d / s1d;
l42d = s0d;
s0a = l0a.clone();
s1d = l36d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l40d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
pc = 622; continue 'run;
}
587 => {
s0a = l0a.clone();
s1d = l34d;
s1d = rt.init("org/joml/Math").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c109::m14"), &[Value::D(s1d)]))?.d();
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
s0d = f64::from_bits(0x3ff0000000000000);
s1a = l0a.clone();
s1d = rt.get_field("org/joml/AxisAngle4d", "z", "D", &s1a)?.d();
s0d = s0d / s1d;
l42d = s0d;
s0a = l0a.clone();
s1d = l38d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l40d;
s2d = l42d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
pc = 622; continue 'run;
}
622 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
624 => {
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
rt.put_field("org/joml/AxisAngle4d", "angle", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l12d;
s2d = l16d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l14d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l4d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l30d;
s1d = s1d * s2d;
rt.put_field("org/joml/AxisAngle4d", "z", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/AxisAngle4d",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/AxisAngle4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaternionfc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Quaterniondc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDDD)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DLorg/joml/Vector3dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DLorg/joml/Vector3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4d;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DDDD)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DLorg/joml/Vector3dc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DLorg/joml/Vector3f;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4fc;)Lorg/joml/AxisAngle4d;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/AxisAngle4f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(D)Lorg/joml/AxisAngle4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Vector3f;)Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(32)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "angle", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
