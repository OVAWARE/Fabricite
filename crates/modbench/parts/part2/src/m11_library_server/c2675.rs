#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getX", "()I", &[Value::R(s2a.clone())])?.i();
s2d = s2i as f64;
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getY", "()I", &[Value::R(s3a.clone())])?.i();
s3d = s3i as f64;
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/core/Vec3i", "getZ", "()I", &[Value::R(s4a.clone())])?.i();
s4d = s4i as f64;
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
    l5d = args.get(3).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1d = l1d;
rt.put_field("net/minecraft/world/phys/Vec3", "x", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l3d;
rt.put_field("net/minecraft/world/phys/Vec3", "y", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1d = l5d;
rt.put_field("net/minecraft/world/phys/Vec3", "z", &s0a, Value::D(s1d))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/world/phys/Vec3"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/world/phys/Vec3")?;
l2a = s0a.take();
pc = 24; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0a = l2a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s0a)?.d();
s1a = l0a.clone();
s1d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s1a)?.d();
s0i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s0d), Value::D(s1d)])?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
40 => {
s0a = l2a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s0a)?.d();
s1a = l0a.clone();
s1d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s1a)?.d();
s0i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s0d), Value::D(s1d)])?.i();
if s0i == 0 { pc = 56; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
56 => {
s0a = l2a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s0a)?.d();
s1a = l0a.clone();
s1d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s1a)?.d();
s0i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s0d), Value::D(s1d)])?.i();
if s0i != 0 { pc = 74; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = 1i32;
pc = 75; continue 'run;
}
74 => {
s0i = 0i32;
pc = 75; continue 'run;
}
75 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s0a)?.d();
s0j = rt.invoke(Call::Static, "java/lang/Double", "doubleToLongBits", "(D)J", &[Value::D(s0d)])?.j();
l2j = s0j;
s0j = l2j;
s1j = l2j;
s2i = 32i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
s0i = s0j as i32;
l1i = s0i;
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s0a)?.d();
s0j = rt.invoke(Call::Static, "java/lang/Double", "doubleToLongBits", "(D)J", &[Value::D(s0d)])?.j();
l2j = s0j;
s0i = 31i32;
s1i = l1i;
s0i = s0i.wrapping_mul(s1i);
s1j = l2j;
s2j = l2j;
s3i = 32i32;
s2j = ((s2j as u64).wrapping_shr(s3i as u32)) as i64;
s1j = s1j ^ s2j;
s1i = s1j as i32;
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s0a)?.d();
s0j = rt.invoke(Call::Static, "java/lang/Double", "doubleToLongBits", "(D)J", &[Value::D(s0d)])?.j();
l2j = s0j;
s0i = 31i32;
s1i = l1i;
s0i = s0i.wrapping_mul(s1i);
s1j = l2j;
s2j = l2j;
s3i = 32i32;
s2j = ((s2j as u64).wrapping_shr(s3i as u32)) as i64;
s1j = s1j ^ s2j;
s1i = s1j as i32;
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s0a)?.d();
s1a = l0a.clone();
s1d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s1a)?.d();
s2a = l0a.clone();
s2d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s2a)?.d();
s0a = rt.concat("(\u{1}, \u{1}, \u{1})", &[], &[(b'D', Value::D(s0d)), (b'D', Value::D(s1d)), (b'D', Value::D(s2d))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s0a)?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "y", "D", &s0a)?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("net/minecraft/world/phys/Vec3", "z", "D", &s0a)?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "x", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
s1a = l0a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s1d)])?.r();
s2a = l0a.clone();
s2d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "z", "()D", &[Value::R(s2a.clone())])?.d();
s2a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s2d)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 3i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m89, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c2675::m58, descriptor: "(Ljava/util/List;)Lnet/minecraft/world/phys/Vec3;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Double")?;
s2d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Double")?;
s3d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l0a.clone();
s5i = 2i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Double")?;
s4d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s4a.clone())])?.d();
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3d: f64 = 0f64;
let mut s4d: f64 = 0f64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "DOUBLE", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c2675::m57, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c2675::m56, descriptor: "(Lnet/minecraft/world/phys/Vec3;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/world/phys/Vec3", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/phys/Vec3$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c2674::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/world/phys/Vec3", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("net/minecraft/network/codec/StreamEncoder", "encode", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Outside { call: Call::Static, owner: "net/minecraft/network/LpVec3", name: "write", descriptor: "(Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;)V" }, vec![]);
s1a = rt.make_lambda("net/minecraft/network/codec/StreamDecoder", "decode", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "net/minecraft/network/LpVec3", name: "read", descriptor: "(Lio/netty/buffer/ByteBuf;)Lnet/minecraft/world/phys/Vec3;" }, vec![]);
s0a = rt.invoke(Call::Static, "net/minecraft/network/codec/StreamCodec", "of", "(Lnet/minecraft/network/codec/StreamEncoder;Lnet/minecraft/network/codec/StreamDecoder;)Lnet/minecraft/network/codec/StreamCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/world/phys/Vec3", "LP_STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x0);
s3d = f64::from_bits(0x0);
s4d = f64::from_bits(0x0);
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
rt.put_static("net/minecraft/world/phys/Vec3", "ZERO", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x3ff0000000000000);
s3d = f64::from_bits(0x0);
s4d = f64::from_bits(0x0);
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
rt.put_static("net/minecraft/world/phys/Vec3", "X_AXIS", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x0);
s3d = f64::from_bits(0x3ff0000000000000);
s4d = f64::from_bits(0x0);
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
rt.put_static("net/minecraft/world/phys/Vec3", "Y_AXIS", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x0);
s3d = f64::from_bits(0x0);
s4d = f64::from_bits(0x3ff0000000000000);
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
rt.put_static("net/minecraft/world/phys/Vec3", "Z_AXIS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/world/phys/Vec3",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/core/Position"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "atLowerCornerOf", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atLowerCornerWithOffset", descriptor: "(Lnet/minecraft/core/Vec3i;DDD)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atCenterOf", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atCenterOfWithY", descriptor: "(Lnet/minecraft/core/Vec3i;D)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atBottomCenterOf", descriptor: "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "upFromBottomCenterOf", descriptor: "(Lnet/minecraft/core/Vec3i;D)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDD)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lnet/minecraft/core/Vec3i;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "vectorTo", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(Lnet/minecraft/world/phys/Vec3;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cross", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtract", descriptor: "(DDD)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(DDD)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closerThan", descriptor: "(Lnet/minecraft/core/Position;D)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceTo", descriptor: "(Lnet/minecraft/world/phys/Vec3;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceToSqr", descriptor: "(Lnet/minecraft/world/phys/Vec3;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceToSqr", descriptor: "(DDD)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closerThan", descriptor: "(Lnet/minecraft/world/phys/Vec3;DD)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "()Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiply", descriptor: "(DDD)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "horizontal", descriptor: "()Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offsetRandom", descriptor: "(Lnet/minecraft/util/RandomSource;F)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offsetRandomXZ", descriptor: "(Lnet/minecraft/util/RandomSource;F)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSqr", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "horizontalDistance", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "horizontalDistanceSqr", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lnet/minecraft/world/phys/Vec3;D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "xRot", descriptor: "(F)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "yRot", descriptor: "(F)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zRot", descriptor: "(F)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateClockwise90", descriptor: "()Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "directionFromRotation", descriptor: "(Lnet/minecraft/world/phys/Vec2;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "directionFromRotation", descriptor: "(FF)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "()Lnet/minecraft/world/phys/Vec2;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "align", descriptor: "(Ljava/util/EnumSet;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/EnumSet<Lnet/minecraft/core/Direction$Axis;>;)Lnet/minecraft/world/phys/Vec3;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lnet/minecraft/core/Direction$Axis;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "with", descriptor: "(Lnet/minecraft/core/Direction$Axis;D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relative", descriptor: "(Lnet/minecraft/core/Direction;D)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()D", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()D", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "z", descriptor: "()D", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toVector3f", descriptor: "()Lorg/joml/Vector3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "projectedOn", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Lnet/minecraft/world/phys/Vec3;)Ljava/util/List;", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/util/List;)Lnet/minecraft/world/phys/Vec3;", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/world/phys/Vec3;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;>;"), annotations: &[] } }, FieldInfo { name: "LP_STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;>;"), annotations: &[] } }, FieldInfo { name: "ZERO", descriptor: "Lnet/minecraft/world/phys/Vec3;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "X_AXIS", descriptor: "Lnet/minecraft/world/phys/Vec3;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Y_AXIS", descriptor: "Lnet/minecraft/world/phys/Vec3;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Z_AXIS", descriptor: "Lnet/minecraft/world/phys/Vec3;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x11, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x11, signature: None, annotations: &[] } }, FieldInfo { name: "z", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x11, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
