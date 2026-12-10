#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/core/Direction", "$VALUES", "[Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lnet/minecraft/core/Direction;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/core/Direction;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("net/minecraft/core/Direction", "data3d", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("net/minecraft/core/Direction", "data2d", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("net/minecraft/core/Direction", "oppositeIndex", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("net/minecraft/core/Direction", "name", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l8a.clone();
rt.put_field("net/minecraft/core/Direction", "axis", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("net/minecraft/core/Direction", "axisDirection", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l9a.clone();
rt.put_field("net/minecraft/core/Direction", "normal", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l9a.clone();
s1a = rt.init("net/minecraft/world/phys/Vec3").and_then(|()| rt.enter(crate::m11_library_server::c2675::m0, &[Value::R(s1a.clone())]))?.r();
rt.put_field("net/minecraft/core/Direction", "normalVec3", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("org/joml/Vector3f")?;
s2a = s1a.clone(); 
s3a = l9a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s3a.clone())])?.i();
s3f = s3i as f32;
s4a = l9a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s4a.clone())])?.i();
s4f = s4i as f32;
s5a = l9a.clone();
s5i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s5a.clone())])?.i();
s5f = s5i as f32;
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s2a.clone()), Value::F(s3f), Value::F(s4f), Value::F(s5f)])?;
rt.put_field("net/minecraft/core/Direction", "normalVec3f", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 54, 1i32 => 69, 2i32 => 79, 3i32 => 97, 4i32 => 112, 5i32 => 130, _ => 44 }; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
54 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
s1f = f32::from_bits(0x40490fdb);
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationX", "(F)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
pc = 145; continue 'run;
}
69 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
pc = 145; continue 'run;
}
79 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
s1f = f32::from_bits(0x3fc90fdb);
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0x40490fdb);
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationXYZ", "(FFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
pc = 145; continue 'run;
}
97 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
s1f = f32::from_bits(0x3fc90fdb);
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationX", "(F)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
pc = 145; continue 'run;
}
112 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
s1f = f32::from_bits(0x3fc90fdb);
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0x3fc90fdb);
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationXYZ", "(FFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
pc = 145; continue 'run;
}
130 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m0"), &[Value::R(s1a.clone())])?;
s1f = f32::from_bits(0x3fc90fdb);
s2f = f32::from_bits(0x0);
s3f = f32::from_bits(0xbfc90fdb);
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "rotationXYZ", "(FFF)Lorg/joml/Quaternionf;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f)])?.r();
pc = 145; continue 'run;
}
145 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "data3d", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "data2d", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "axisDirection", "Lnet/minecraft/core/Direction$AxisDirection;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "oppositeIndex", "I", &s0a)?.i();
s0a = rt.init("net/minecraft/core/Direction").and_then(|()| rt.enter(crate::m11_library_server::c33::m31, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 42, 1i32 => 67, 2i32 => 92, _ => 32 }; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 56; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 60; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getClockWiseX", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
67 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 81; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 85; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
85 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getClockWise", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
92 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 106; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 110; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
110 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getClockWiseZ", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
114 => {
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 42, 1i32 => 67, 2i32 => 92, _ => 32 }; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 56; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 60; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getCounterClockWiseX", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
67 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 81; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 85; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
85 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getCounterClockWise", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
92 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 106; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 110; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l0a.clone();
pc = 114; continue 'run;
}
110 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getCounterClockWiseZ", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 114; continue 'run;
}
114 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 2i32 => 36, 3i32 => 48, 4i32 => 54, 5i32 => 42, _ => 60 }; continue 'run;
}
36 => {
s0a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
42 => {
s0a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
48 => {
s0a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
54 => {
s0a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
60 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get Y-rotated facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 48, 1i32 => 36, 2i32 => 42, 3i32 => 54, _ => 60 }; continue 'run;
}
36 => {
s0a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
42 => {
s0a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
48 => {
s0a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
54 => {
s0a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
60 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get X-rotated facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 48, 1i32 => 36, 2i32 => 54, 3i32 => 42, _ => 60 }; continue 'run;
}
36 => {
s0a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
42 => {
s0a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
48 => {
s0a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
54 => {
s0a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
60 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get X-rotated facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 56, 1i32 => 44, 2i32 => 68, 3i32 => 68, 4i32 => 62, 5i32 => 50, _ => 68 }; continue 'run;
}
44 => {
s0a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
50 => {
s0a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
56 => {
s0a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
62 => {
s0a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
68 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get Z-rotated facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
85 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 56, 1i32 => 44, 2i32 => 68, 3i32 => 68, 4i32 => 50, 5i32 => 62, _ => 68 }; continue 'run;
}
44 => {
s0a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
50 => {
s0a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
56 => {
s0a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
62 => {
s0a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
pc = 85; continue 'run;
}
68 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get Z-rotated facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
85 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 2i32 => 36, 3i32 => 48, 4i32 => 54, 5i32 => 42, _ => 60 }; continue 'run;
}
36 => {
s0a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
42 => {
s0a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
48 => {
s0a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
54 => {
s0a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
pc = 77; continue 'run;
}
60 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Unable to get CCW facing of \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getUnitVec3i", "()Lnet/minecraft/core/Vec3i;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/core/Direction", "normalVec3f", "Lorg/joml/Vector3fc;", &s2a)?.r();
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m3"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "name", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "axis", "Lnet/minecraft/core/Direction$Axis;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/core/Direction", "BY_3D_DATA", "[Lnet/minecraft/core/Direction;")?.r();
s1i = l0i;
s2a = rt.get_static("net/minecraft/core/Direction", "BY_3D_DATA", "[Lnet/minecraft/core/Direction;")?.r();
s2i = rt.array_length(&s2a)?;
s1i = rt.irem(s1i, s2i)?;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m8, &[Value::I(s1i)]))?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/core/Direction", "BY_2D_DATA", "[Lnet/minecraft/core/Direction;")?.r();
s1i = l0i;
s2a = rt.get_static("net/minecraft/core/Direction", "BY_2D_DATA", "[Lnet/minecraft/core/Direction;")?.r();
s2i = rt.array_length(&s2a)?;
s1i = rt.irem(s1i, s2i)?;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m8, &[Value::I(s1i)]))?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "data2d", "I", &s0a)?.i();
s1i = 3i32;
s0i = s0i & s1i;
s1i = 90i32;
s0i = s0i.wrapping_mul(s1i);
s0f = s0i as f32;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "name", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "name", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getAxis", "()Lnet/minecraft/core/Direction$Axis;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "isVertical", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
pc = 25; continue 'run;
}
17 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m52, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normalVec3", "Lnet/minecraft/world/phys/Vec3;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normalVec3f", "Lorg/joml/Vector3fc;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s1f = f32::from_bits(0x3c8efa35);
s0f = s0f * s1f;
l2f = s0f;
s0f = l2f;
s0d = s0f as f64;
s0f = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m1, &[Value::D(s0d)]))?.f();
s0f = -s0f;
l3f = s0f;
s0f = l2f;
s0d = s0f as f64;
s0f = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m2, &[Value::D(s0d)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s0a.clone())])?.i();
s0f = s0i as f32;
s1f = l3f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/core/Direction", "normal", "Lnet/minecraft/core/Vec3i;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i <= 0 { pc = 50; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = 1i32;
pc = 51; continue 'run;
}
50 => {
s0i = 0i32;
pc = 51; continue 'run;
}
51 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 6i32;
s0a = rt.new_ref_array("net/minecraft/core/Direction", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Expected a vertical direction"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("net/minecraft/core/Direction", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "data2d", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getAxis", "()Lnet/minecraft/core/Direction$Axis;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "isHorizontal", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("net/minecraft/core/Direction", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction", "data3d", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "get2DDataValue", "()I", &[Value::R(s0a.clone())])?.i();
s0i = (s0i as i8) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "get3DDataValue", "()I", &[Value::R(s0a.clone())])?.i();
s0i = (s0i as i8) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12i: i32 = 0i32;
let mut s13i: i32 = 0i32;
let mut s14i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("DOWN"));
s3i = 0i32;
s4i = 0i32;
s5i = 1i32;
s6i = -1i32;
s7a = Some(rt.intern("down"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = 0i32;
s13i = -1i32;
s14i = 0i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "DOWN", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UP"));
s3i = 1i32;
s4i = 1i32;
s5i = 0i32;
s6i = -1i32;
s7a = Some(rt.intern("up"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = 0i32;
s13i = 1i32;
s14i = 0i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "UP", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NORTH"));
s3i = 2i32;
s4i = 2i32;
s5i = 3i32;
s6i = 2i32;
s7a = Some(rt.intern("north"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = 0i32;
s13i = 0i32;
s14i = -1i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "NORTH", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("SOUTH"));
s3i = 3i32;
s4i = 3i32;
s5i = 2i32;
s6i = 0i32;
s7a = Some(rt.intern("south"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = 0i32;
s13i = 0i32;
s14i = 1i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "SOUTH", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("WEST"));
s3i = 4i32;
s4i = 4i32;
s5i = 5i32;
s6i = 1i32;
s7a = Some(rt.intern("west"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = -1i32;
s13i = 0i32;
s14i = 0i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "WEST", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("EAST"));
s3i = 5i32;
s4i = 5i32;
s5i = 4i32;
s6i = 3i32;
s7a = Some(rt.intern("east"));
s8a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s9a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
s10a = rt.new_object("net/minecraft/core/Vec3i")?;
s11a = s10a.clone(); 
s12i = 1i32;
s13i = 0i32;
s14i = 0i32;
rt.enter(crate::m11_library_server::c100::m1, &[Value::R(s11a.clone()), Value::I(s12i), Value::I(s13i), Value::I(s14i)])?;
rt.enter(crate::m11_library_server::c33::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.put_static("net/minecraft/core/Direction", "EAST", Value::R(s0a.clone()))?;
s0a = rt.init("net/minecraft/core/Direction").and_then(|()| rt.enter(crate::m11_library_server::c33::m51, &[]))?.r();
rt.put_static("net/minecraft/core/Direction", "$VALUES", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m0, descriptor: "()[Lnet/minecraft/core/Direction;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/StringRepresentable").and_then(|()| rt.enter(crate::m11_library_server::c580::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/core/Direction", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction", "CODEC", "Lnet/minecraft/util/StringRepresentable$EnumCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m44, descriptor: "(Lnet/minecraft/core/Direction;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "net/minecraft/util/StringRepresentable$EnumCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/core/Direction", "VERTICAL_CODEC", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Outside { call: Call::Virtual, owner: "net/minecraft/core/Direction", name: "get3DDataValue", descriptor: "()I" }, vec![]);
s1a = rt.init("net/minecraft/core/Direction").and_then(|()| rt.enter(crate::m11_library_server::c33::m0, &[]))?.r();
s2a = rt.get_static("net/minecraft/util/ByIdMap$OutOfBoundsStrategy", "WRAP", "Lnet/minecraft/util/ByIdMap$OutOfBoundsStrategy;")?.r();
s0a = rt.init("net/minecraft/util/ByIdMap").and_then(|()| rt.enter(crate::m11_library_server::c438::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/core/Direction", "BY_ID", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction", "BY_ID", "Ljava/util/function/IntFunction;")?.r();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Outside { call: Call::Virtual, owner: "net/minecraft/core/Direction", name: "get3DDataValue", descriptor: "()I" }, vec![]);
s0a = rt.invoke(Call::Static, "net/minecraft/network/codec/ByteBufCodecs", "idMapper", "(Ljava/util/function/IntFunction;Ljava/util/function/ToIntFunction;)Lnet/minecraft/network/codec/StreamCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/core/Direction", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "BYTE", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m31, descriptor: "(I)Lnet/minecraft/core/Direction;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m59, descriptor: "(Lnet/minecraft/core/Direction;)Ljava/lang/Byte;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/Direction", "LEGACY_ID_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "BYTE", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m32, descriptor: "(I)Lnet/minecraft/core/Direction;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m58, descriptor: "(Lnet/minecraft/core/Direction;)Ljava/lang/Byte;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/Direction", "LEGACY_ID_CODEC_2D", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
s2a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c559::m4"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/core/Direction", "YXZ_AXIS_ORDER", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
s2a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c559::m4"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/core/Direction", "YZX_AXIS_ORDER", Value::R(s0a.clone()))?;
s0a = rt.init("net/minecraft/core/Direction").and_then(|()| rt.enter(crate::m11_library_server::c33::m0, &[]))?.r();
rt.put_static("net/minecraft/core/Direction", "VALUES", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction", "VALUES", "[Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_server::c33::m57, descriptor: "(Lnet/minecraft/core/Direction;)I", is_static: true }, vec![]);
s1a = rt.invoke(Call::Static, "java/util/Comparator", "comparingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/Comparator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "sorted", "(Ljava/util/Comparator;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m56, descriptor: "(I)[Lnet/minecraft/core/Direction;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/core/Direction;")?;
rt.put_static("net/minecraft/core/Direction", "BY_3D_DATA", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/Direction", "VALUES", "[Lnet/minecraft/core/Direction;")?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m11_library_server::c33::m55, descriptor: "(Lnet/minecraft/core/Direction;)Z", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_server::c33::m54, descriptor: "(Lnet/minecraft/core/Direction;)I", is_static: true }, vec![]);
s1a = rt.invoke(Call::Static, "java/util/Comparator", "comparingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/Comparator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "sorted", "(Ljava/util/Comparator;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c33::m53, descriptor: "(I)[Lnet/minecraft/core/Direction;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/core/Direction;")?;
rt.put_static("net/minecraft/core/Direction", "BY_2D_DATA", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/Direction",
    super_name: "java/lang/Enum",
    interfaces: &["net/minecraft/core/Directional", "net/minecraft/util/StringRepresentable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lnet/minecraft/core/Direction;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;IIIILjava/lang/String;Lnet/minecraft/core/Direction$AxisDirection;Lnet/minecraft/core/Direction$Axis;Lnet/minecraft/core/Vec3i;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(IIILjava/lang/String;Lnet/minecraft/core/Direction$AxisDirection;Lnet/minecraft/core/Direction$Axis;Lnet/minecraft/core/Vec3i;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "orderedByNearest", descriptor: "(Lnet/minecraft/world/entity/Entity;)[Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeDirectionArray", descriptor: "(Lnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;Lnet/minecraft/core/Direction;)[Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Matrix4fc;Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "allShuffled", descriptor: "(Lnet/minecraft/util/RandomSource;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/util/RandomSource;)Ljava/util/Collection<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "()Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Ljava/util/stream/Stream<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getYRot", descriptor: "(Lnet/minecraft/core/Direction;)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRotation", descriptor: "()Lorg/joml/Quaternionf;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get3DDataValue", descriptor: "()I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get2DDataValue", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAxisDirection", descriptor: "()Lnet/minecraft/core/Direction$AxisDirection;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFacingAxis", descriptor: "(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOpposite", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getClockWise", descriptor: "(Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/Direction;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCounterClockWise", descriptor: "(Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/Direction;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getClockWise", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getClockWiseX", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCounterClockWiseX", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getClockWiseZ", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCounterClockWiseZ", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCounterClockWise", descriptor: "()Lnet/minecraft/core/Direction;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStepX", descriptor: "()I", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStepY", descriptor: "()I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStepZ", descriptor: "()I", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStep", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "step", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAxis", descriptor: "()Lnet/minecraft/core/Direction$Axis;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "byName", descriptor: "(Ljava/lang/String;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from3DDataValue", descriptor: "(I)Lnet/minecraft/core/Direction;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from2DDataValue", descriptor: "(I)Lnet/minecraft/core/Direction;", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromYRot", descriptor: "(D)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAxisAndDirection", descriptor: "(Lnet/minecraft/core/Direction$Axis;Lnet/minecraft/core/Direction$AxisDirection;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toYRot", descriptor: "()F", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRandom", descriptor: "(Lnet/minecraft/util/RandomSource;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getApproximateNearest", descriptor: "(DDD)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getApproximateNearest", descriptor: "(FFF)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getApproximateNearest", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNearest", descriptor: "(IIILnet/minecraft/core/Direction;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNearest", descriptor: "(Lnet/minecraft/core/Vec3i;Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSerializedName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "verifyVertical", descriptor: "(Lnet/minecraft/core/Direction;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lnet/minecraft/core/Direction;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lnet/minecraft/core/Direction$AxisDirection;Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/Direction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "axisStepOrder", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lcom/google/common/collect/ImmutableList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/world/phys/Vec3;)Lcom/google/common/collect/ImmutableList<Lnet/minecraft/core/Direction$Axis;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getUnitVec3i", descriptor: "()Lnet/minecraft/core/Vec3i;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnitVec3", descriptor: "()Lnet/minecraft/world/phys/Vec3;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnitVec3f", descriptor: "()Lorg/joml/Vector3fc;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFacingAngle", descriptor: "(F)Z", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lnet/minecraft/core/Direction;", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$verifyVertical$0", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$BY_2D_DATA$0", descriptor: "(I)[Lnet/minecraft/core/Direction;", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Lnet/minecraft/core/Direction;)I", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Lnet/minecraft/core/Direction;)Z", is_static: true, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$BY_3D_DATA$0", descriptor: "(I)[Lnet/minecraft/core/Direction;", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Lnet/minecraft/core/Direction;)I", is_static: true, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Lnet/minecraft/core/Direction;)Ljava/lang/Byte;", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Lnet/minecraft/core/Direction;)Ljava/lang/Byte;", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DOWN", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "UP", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NORTH", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "SOUTH", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "WEST", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "EAST", descriptor: "Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CODEC", descriptor: "Lnet/minecraft/util/StringRepresentable$EnumCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/util/StringRepresentable$EnumCodec<Lnet/minecraft/core/Direction;>;"), annotations: &[] } }, FieldInfo { name: "VERTICAL_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/core/Direction;>;"), annotations: &[] } }, FieldInfo { name: "BY_ID", descriptor: "Ljava/util/function/IntFunction;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Ljava/util/function/IntFunction<Lnet/minecraft/core/Direction;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/core/Direction;>;"), annotations: &[] } }, FieldInfo { name: "LEGACY_ID_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/core/Direction;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "LEGACY_ID_CODEC_2D", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/core/Direction;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "YXZ_AXIS_ORDER", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/common/collect/ImmutableList<Lnet/minecraft/core/Direction$Axis;>;"), annotations: &[] } }, FieldInfo { name: "YZX_AXIS_ORDER", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/common/collect/ImmutableList<Lnet/minecraft/core/Direction$Axis;>;"), annotations: &[] } }, FieldInfo { name: "data3d", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "oppositeIndex", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "data2d", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "axis", descriptor: "Lnet/minecraft/core/Direction$Axis;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "axisDirection", descriptor: "Lnet/minecraft/core/Direction$AxisDirection;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "normal", descriptor: "Lnet/minecraft/core/Vec3i;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "normalVec3", descriptor: "Lnet/minecraft/world/phys/Vec3;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "normalVec3f", descriptor: "Lorg/joml/Vector3fc;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "VALUES", descriptor: "[Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BY_3D_DATA", descriptor: "[Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BY_2D_DATA", descriptor: "[Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lnet/minecraft/core/Direction;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lnet/minecraft/core/Direction;>;Lnet/minecraft/core/Directional;Lnet/minecraft/util/StringRepresentable;"), annotations: &[] },
    record: &[],
};
