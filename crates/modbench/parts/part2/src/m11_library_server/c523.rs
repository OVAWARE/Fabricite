#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2d: f64 = 0f64;
let mut s2j: i64 = 0i64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/util/Mth", "SIN", "[F")?.r();
s1d = l0d;
s2d = f64::from_bits(0x40c45f306dc9c883);
s1d = s1d * s2d;
s1j = s1d as i64;
s2j = 65535i64;
s1j = s1j & s2j;
s1i = s1j as i32;
s0f = rt.array_load(&s0a, s1i)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2d: f64 = 0f64;
let mut s2j: i64 = 0i64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/util/Mth", "SIN", "[F")?.r();
s1d = l0d;
s2d = f64::from_bits(0x40c45f306dc9c883);
s1d = s1d * s2d;
s2d = f64::from_bits(0x40d0000000000000);
s1d = s1d + s2d;
s1j = s1d as i64;
s2j = 65535i64;
s1j = s1j & s2j;
s1i = s1j as i32;
s0f = rt.array_load(&s0a, s1i)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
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

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = l1i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
s1i = l2i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
    l2d = args.get(1).map_or(0f64, |value| value.d());
    l4d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = l2d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 8; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l2d;
return Ok(Value::D(s0d));
}
8 => {
s0d = l0d;
s1d = l4d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "min", "(DD)D", &[Value::D(s0d), Value::D(s1d)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = l1i;
s0i = rt.invoke(Call::Static, "java/lang/Math", "floorMod", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i | s1i;
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 2i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i | s1i;
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 4i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i | s1i;
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 8i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i | s1i;
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 16i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i | s1i;
l1i = s0i;
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i == 0 { pc = 16; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l0i;
s1i = l0i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = s0i & s1i;
if s0i != 0 { pc = 16; continue 'run; }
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

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m47, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l0i;
pc = 15; continue 'run;
}
11 => {
s0i = l0i;
s0i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m45, &[Value::I(s0i)]))?.i();
pc = 15; continue 'run;
}
15 => {
l0i = s0i;
s0a = rt.get_static("net/minecraft/util/Mth", "MULTIPLY_DE_BRUIJN_BIT_POSITION", "[I")?.r();
s1i = l0i;
s1j = s1i as i64;
s2j = 125613361i64;
s1j = s1j.wrapping_mul(s2j);
s2i = 27i32;
s1j = s1j.wrapping_shr(s2i as u32);
s1i = s1j as i32;
s2i = 31i32;
s1i = s1i & s2i;
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m49, &[Value::I(s0i)]))?.i();
s1i = l0i;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m47, &[Value::I(s1i)]))?.i();
if s1i == 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s1i = 0i32;
pc = 16; continue 'run;
}
15 => {
s1i = 1i32;
pc = 16; continue 'run;
}
16 => {
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = l0d;
s0d = s0d * s1d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3d: f64 = 0f64;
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
if s0i >= s1i { pc = 27; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l1i;
s2d = s2i as f64;
s3d = f64::from_bits(0x40c45f306dc9c883);
s2d = s2d / s3d;
s2d = rt.invoke(Call::Static, "java/lang/Math", "sin", "(D)D", &[Value::D(s2d)])?.d();
s2f = s2d as f32;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
27 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4f: f32 = 0f32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x40000000);
s0f = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m3, &[Value::F(s0f)]))?.f();
rt.put_static("net/minecraft/util/Mth", "SQRT_OF_TWO", Value::F(s0f))?;
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0x3f800000);
s4f = f32::from_bits(0x0);
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
rt.put_static("net/minecraft/util/Mth", "Y_AXIS", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2f = f32::from_bits(0x3f800000);
s3f = f32::from_bits(0x0);
s4f = f32::from_bits(0x0);
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
rt.put_static("net/minecraft/util/Mth", "X_AXIS", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0x0);
s4f = f32::from_bits(0x3f800000);
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
rt.put_static("net/minecraft/util/Mth", "Z_AXIS", Value::R(s0a.clone()))?;
s0i = 65536i32;
s0a = rt.new_array(b'F', s0i)?;
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c523::m117, descriptor: "([F)V", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "[F")?;
rt.put_static("net/minecraft/util/Mth", "SIN", Value::R(s0a.clone()))?;
s0i = 32i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 28i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 29i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 14i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 24i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 30i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 22i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 20i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 15i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 25i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 17i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 4i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 8i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3i = 31i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 17i32;
s3i = 27i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 18i32;
s3i = 13i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 19i32;
s3i = 23i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 20i32;
s3i = 21i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 21i32;
s3i = 19i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 22i32;
s3i = 16i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 23i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 24i32;
s3i = 26i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 25i32;
s3i = 12i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 26i32;
s3i = 18i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 27i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 28i32;
s3i = 11i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 29i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 30i32;
s3i = 10i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 31i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("net/minecraft/util/Mth", "MULTIPLY_DE_BRUIJN_BIT_POSITION", Value::R(s0a.clone()))?;
s0j = 4805340802404319232i64;
s0d = rt.invoke(Call::Static, "java/lang/Double", "longBitsToDouble", "(J)D", &[Value::J(s0j)])?.d();
rt.put_static("net/minecraft/util/Mth", "FRAC_BIAS", Value::D(s0d))?;
s0i = 257i32;
s0a = rt.new_array(b'D', s0i)?;
rt.put_static("net/minecraft/util/Mth", "ASIN_TAB", Value::R(s0a.clone()))?;
s0i = 257i32;
s0a = rt.new_array(b'D', s0i)?;
rt.put_static("net/minecraft/util/Mth", "COS_TAB", Value::R(s0a.clone()))?;
s0i = 0i32;
l0i = s0i;
pc = 279; continue 'run;
}
279 => {
s0i = l0i;
s1i = 257i32;
if s0i >= s1i { pc = 319; continue 'run; }
pc = 286; continue 'run;
}
286 => {
s0i = l0i;
s0d = s0i as f64;
s1d = f64::from_bits(0x4070000000000000);
s0d = s0d / s1d;
l1d = s0d;
s0d = l1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "asin", "(D)D", &[Value::D(s0d)])?.d();
l3d = s0d;
s0a = rt.get_static("net/minecraft/util/Mth", "COS_TAB", "[D")?.r();
s1i = l0i;
s2d = l3d;
s2d = rt.invoke(Call::Static, "java/lang/Math", "cos", "(D)D", &[Value::D(s2d)])?.d();
rt.array_store(&s0a, s1i, Value::D(s2d))?;
s0a = rt.get_static("net/minecraft/util/Mth", "ASIN_TAB", "[D")?.r();
s1i = l0i;
s2d = l3d;
rt.array_store(&s0a, s1i, Value::D(s2d))?;
l0i = l0i.wrapping_add(1i32);
pc = 279; continue 'run;
}
319 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/Mth",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sin", descriptor: "(D)F", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cos", descriptor: "(D)F", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sqrt", descriptor: "(F)F", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(F)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(D)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lfloor", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abs", descriptor: "(I)I", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(D)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceilLong", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(III)I", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(JJJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clamp", descriptor: "(DDD)D", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clampedLerp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clampedLerp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absMax", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absMax", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absMax", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "chessboardDistance", descriptor: "(IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floorDiv", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextInt", descriptor: "(Lnet/minecraft/util/RandomSource;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextFloat", descriptor: "(Lnet/minecraft/util/RandomSource;FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextDouble", descriptor: "(Lnet/minecraft/util/RandomSource;DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equal", descriptor: "(FF)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equal", descriptor: "(DD)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveModulo", descriptor: "(II)I", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveModulo", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveModulo", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isMultipleOf", descriptor: "(II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "packDegrees", descriptor: "(F)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unpackDegrees", descriptor: "(B)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapDegrees", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapDegrees", descriptor: "(J)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapDegrees", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapDegrees", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapDegrees90", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "degreesDifference", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "degreesDifferenceAbs", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateIfNecessary", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "approach", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "approachDegrees", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "(Ljava/lang/String;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smallestEncompassingPowerOfTwo", descriptor: "(I)I", is_static: true, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smallestSquareSide", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPowerOfTwo", descriptor: "(I)Z", is_static: true, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPowerOfTwo", descriptor: "(J)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceillog2", descriptor: "(I)I", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "log2", descriptor: "(I)I", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "frac", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "frac", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSeed", descriptor: "(Lnet/minecraft/core/Vec3i;)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getSeed", descriptor: "(III)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "createInsecureUUID", descriptor: "(Lnet/minecraft/util/RandomSource;)Ljava/util/UUID;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverseLerp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverseLerp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rayIntersectsAABB", descriptor: "(Lnet/minecraft/world/phys/Vec3;Lnet/minecraft/world/phys/Vec3;Lnet/minecraft/world/phys/AABB;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atan2", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invSqrt", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invSqrt", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fastInvSqrt", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fastInvCubeRoot", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hsvToRgb", descriptor: "(FFF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hsvToArgb", descriptor: "(FFFI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "murmurHash3Mixer", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "(IILjava/util/function/IntPredicate;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerpInt", descriptor: "(FII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerpDiscrete", descriptor: "(FII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp2", descriptor: "(FFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp3", descriptor: "(FFFFFFFFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(DLnet/minecraft/world/phys/Vec3;Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp2", descriptor: "(DDDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp3", descriptor: "(DDDDDDDDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "catmullrom", descriptor: "(FFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smoothstep", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smoothstepDerivative", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sign", descriptor: "(D)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotLerp", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotLerp", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotLerpRad", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "triangleWave", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "square", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cube", descriptor: "(F)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "square", descriptor: "(D)D", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "square", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "square", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clampedMap", descriptor: "(DDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clampedMap", descriptor: "(FFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(DDDDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(FFFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wobble", descriptor: "(D)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundToward", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "roundToward", descriptor: "(JJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveCeilDiv", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveCeilDiv", descriptor: "(JJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "randomBetweenInclusive", descriptor: "(Lnet/minecraft/util/RandomSource;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "randomBetween", descriptor: "(Lnet/minecraft/util/RandomSource;FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "(Lnet/minecraft/util/RandomSource;FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(DD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(DDD)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(FFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quantize", descriptor: "(DI)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "outFromOrigin", descriptor: "(III)Ljava/util/stream/IntStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "outFromOrigin", descriptor: "(IIII)Ljava/util/stream/IntStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAroundAxis", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionf;Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulAndTruncate", descriptor: "(Lorg/apache/commons/lang3/math/Fraction;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$outFromOrigin$1", descriptor: "(IIIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$outFromOrigin$0", descriptor: "(IIII)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "([F)V", is_static: true, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UUID_VERSION", descriptor: "J", is_static: true, constant: Some(Constant::Long(61440)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "UUID_VERSION_TYPE_4", descriptor: "J", is_static: true, constant: Some(Constant::Long(16384)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "UUID_VARIANT", descriptor: "J", is_static: true, constant: Some(Constant::Long(-4611686018427387904)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "UUID_VARIANT_2", descriptor: "J", is_static: true, constant: Some(Constant::Long(-9223372036854775808)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PI", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x40490fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "HALF_PI", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3fc90fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TWO_PI", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x40c90fdb))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEG_TO_RAD", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3c8efa35))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "RAD_TO_DEG", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x42652ee0))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EPSILON", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3727c5ac))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SQRT_OF_TWO", descriptor: "F", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Y_AXIS", descriptor: "Lorg/joml/Vector3fc;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "X_AXIS", descriptor: "Lorg/joml/Vector3fc;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Z_AXIS", descriptor: "Lorg/joml/Vector3fc;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SIN_QUANTIZATION", descriptor: "I", is_static: true, constant: Some(Constant::Int(65536)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SIN_MASK", descriptor: "I", is_static: true, constant: Some(Constant::Int(65535)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "COS_OFFSET", descriptor: "I", is_static: true, constant: Some(Constant::Int(16384)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SIN_SCALE", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x40c45f306dc9c883))), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SIN", descriptor: "[F", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MULTIPLY_DE_BRUIJN_BIT_POSITION", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ONE_SIXTH", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3fc5555555555555))), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FRAC_EXP", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LUT_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(257)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FRAC_BIAS", descriptor: "D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ASIN_TAB", descriptor: "[D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "COS_TAB", descriptor: "[D", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
