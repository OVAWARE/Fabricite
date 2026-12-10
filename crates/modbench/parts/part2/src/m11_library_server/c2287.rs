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
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "$VALUES", "[Lnet/minecraft/world/level/block/Rotation;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lnet/minecraft/world/level/block/Rotation;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/world/level/block/Rotation;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("net/minecraft/world/level/block/Rotation"));
s1a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/Enum", "valueOf", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/world/level/block/Rotation")?;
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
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
rt.put_field("net/minecraft/world/level/block/Rotation", "index", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("net/minecraft/world/level/block/Rotation", "id", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("net/minecraft/world/level/block/Rotation", "rotation", &s0a, Value::R(s1a.clone()))?;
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
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 1i32 => 170, 2i32 => 32, 3i32 => 102, _ => 238 }; continue 'run;
}
32 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 78, 1i32 => 84, 2i32 => 90, 3i32 => 96, _ => 68 }; continue 'run;
}
68 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
78 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
84 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
90 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "NONE", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
96 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
102 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 146, 1i32 => 152, 2i32 => 158, 3i32 => 164, _ => 136 }; continue 'run;
}
136 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
146 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
152 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "NONE", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
158 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
164 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
170 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 214, 1i32 => 220, 2i32 => 226, 3i32 => 232, _ => 204 }; continue 'run;
}
204 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
214 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
220 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
226 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
232 => {
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "NONE", "Lnet/minecraft/world/level/block/Rotation;")?.r();
pc = 239; continue 'run;
}
238 => {
s0a = l0a.clone();
pc = 239; continue 'run;
}
239 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/world/level/block/Rotation", "rotation", "Lcom/mojang/math/OctahedralGroup;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getAxis", "()Lnet/minecraft/core/Direction$Axis;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 1i32 => 58, 2i32 => 44, 3i32 => 51, _ => 65 }; continue 'run;
}
44 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getOpposite", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
51 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getCounterClockWise", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
58 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getClockWise", "()Lnet/minecraft/core/Direction;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
65 => {
s0a = l1a.clone();
pc = 66; continue 'run;
}
66 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 1i32 => 54, 2i32 => 32, 3i32 => 42, _ => 64 }; continue 'run;
}
32 => {
s0i = l1i;
s1i = l2i;
s2i = 2i32;
s1i = rt.idiv(s1i, s2i)?;
s0i = s0i.wrapping_add(s1i);
s1i = l2i;
s0i = rt.irem(s0i, s1i)?;
pc = 65; continue 'run;
}
42 => {
s0i = l1i;
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_mul(s2i);
s2i = 4i32;
s1i = rt.idiv(s1i, s2i)?;
s0i = s0i.wrapping_add(s1i);
s1i = l2i;
s0i = rt.irem(s0i, s1i)?;
pc = 65; continue 'run;
}
54 => {
s0i = l1i;
s1i = l2i;
s2i = 4i32;
s1i = rt.idiv(s1i, s2i)?;
s0i = s0i.wrapping_add(s1i);
s1i = l2i;
s0i = rt.irem(s0i, s1i)?;
pc = 65; continue 'run;
}
64 => {
s0i = l1i;
pc = 65; continue 'run;
}
65 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/world/level/block/Rotation", "id", "Ljava/lang/String;", &s0a)?.r();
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
s0i = rt.get_field("net/minecraft/world/level/block/Rotation", "index", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 4i32;
s0a = rt.new_ref_array("net/minecraft/world/level/block/Rotation", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("net/minecraft/world/level/block/Rotation", "NONE", "Lnet/minecraft/world/level/block/Rotation;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", "Lnet/minecraft/world/level/block/Rotation;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/level/block/Rotation")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NONE"));
s3i = 0i32;
s4i = 0i32;
s5a = Some(rt.intern("none"));
s6a = rt.get_static("com/mojang/math/OctahedralGroup", "IDENTITY", "Lcom/mojang/math/OctahedralGroup;")?.r();
rt.enter(crate::m11_library_server::c2287::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.put_static("net/minecraft/world/level/block/Rotation", "NONE", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/level/block/Rotation")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CLOCKWISE_90"));
s3i = 1i32;
s4i = 1i32;
s5a = Some(rt.intern("clockwise_90"));
s6a = rt.get_static("com/mojang/math/OctahedralGroup", "ROT_90_Y_NEG", "Lcom/mojang/math/OctahedralGroup;")?.r();
rt.enter(crate::m11_library_server::c2287::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.put_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/level/block/Rotation")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CLOCKWISE_180"));
s3i = 2i32;
s4i = 2i32;
s5a = Some(rt.intern("180"));
s6a = rt.get_static("com/mojang/math/OctahedralGroup", "ROT_180_FACE_XZ", "Lcom/mojang/math/OctahedralGroup;")?.r();
rt.enter(crate::m11_library_server::c2287::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.put_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/world/level/block/Rotation")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("COUNTERCLOCKWISE_90"));
s3i = 3i32;
s4i = 3i32;
s5a = Some(rt.intern("counterclockwise_90"));
s6a = rt.get_static("com/mojang/math/OctahedralGroup", "ROT_90_Y_POS", "Lcom/mojang/math/OctahedralGroup;")?.r();
rt.enter(crate::m11_library_server::c2287::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.put_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", Value::R(s0a.clone()))?;
s0a = rt.init("net/minecraft/world/level/block/Rotation").and_then(|()| rt.enter(crate::m11_library_server::c2287::m11, &[]))?.r();
rt.put_static("net/minecraft/world/level/block/Rotation", "$VALUES", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Outside { call: Call::Virtual, owner: "net/minecraft/world/level/block/Rotation", name: "getIndex", descriptor: "()I" }, vec![]);
s1a = rt.init("net/minecraft/world/level/block/Rotation").and_then(|()| rt.enter(crate::m11_library_server::c2287::m0, &[]))?.r();
s2a = rt.get_static("net/minecraft/util/ByIdMap$OutOfBoundsStrategy", "WRAP", "Lnet/minecraft/util/ByIdMap$OutOfBoundsStrategy;")?.r();
s0a = rt.init("net/minecraft/util/ByIdMap").and_then(|()| rt.enter(crate::m11_library_server::c438::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/world/level/block/Rotation", "BY_ID", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c2287::m0, descriptor: "()[Lnet/minecraft/world/level/block/Rotation;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/StringRepresentable").and_then(|()| rt.enter(crate::m11_library_server::c580::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/world/level/block/Rotation", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/world/level/block/Rotation", "BY_ID", "Ljava/util/function/IntFunction;")?.r();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Outside { call: Call::Virtual, owner: "net/minecraft/world/level/block/Rotation", name: "getIndex", descriptor: "()I" }, vec![]);
s0a = rt.invoke(Call::Static, "net/minecraft/network/codec/ByteBufCodecs", "idMapper", "(Ljava/util/function/IntFunction;Ljava/util/function/ToIntFunction;)Lnet/minecraft/network/codec/StreamCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/world/level/block/Rotation", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c2287::m1, descriptor: "(Ljava/lang/String;)Lnet/minecraft/world/level/block/Rotation;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m34, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/world/level/block/Rotation", "LEGACY_CODEC", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/world/level/block/Rotation",
    super_name: "java/lang/Enum",
    interfaces: &["net/minecraft/util/StringRepresentable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lnet/minecraft/world/level/block/Rotation;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/world/level/block/Rotation;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;IILjava/lang/String;Lcom/mojang/math/OctahedralGroup;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(ILjava/lang/String;Lcom/mojang/math/OctahedralGroup;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getRotated", descriptor: "(Lnet/minecraft/world/level/block/Rotation;)Lnet/minecraft/world/level/block/Rotation;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "()Lcom/mojang/math/OctahedralGroup;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lnet/minecraft/core/Direction;)Lnet/minecraft/core/Direction;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(II)I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRandom", descriptor: "(Lnet/minecraft/util/RandomSource;)Lnet/minecraft/world/level/block/Rotation;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getShuffled", descriptor: "(Lnet/minecraft/util/RandomSource;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lnet/minecraft/util/RandomSource;)Ljava/util/List<Lnet/minecraft/world/level/block/Rotation;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSerializedName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIndex", descriptor: "()I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lnet/minecraft/world/level/block/Rotation;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NONE", descriptor: "Lnet/minecraft/world/level/block/Rotation;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CLOCKWISE_90", descriptor: "Lnet/minecraft/world/level/block/Rotation;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CLOCKWISE_180", descriptor: "Lnet/minecraft/world/level/block/Rotation;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "COUNTERCLOCKWISE_90", descriptor: "Lnet/minecraft/world/level/block/Rotation;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "BY_ID", descriptor: "Ljava/util/function/IntFunction;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Ljava/util/function/IntFunction<Lnet/minecraft/world/level/block/Rotation;>;"), annotations: &[] } }, FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/world/level/block/Rotation;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/level/block/Rotation;>;"), annotations: &[] } }, FieldInfo { name: "LEGACY_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/world/level/block/Rotation;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "index", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "id", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "rotation", descriptor: "Lcom/mojang/math/OctahedralGroup;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lnet/minecraft/world/level/block/Rotation;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lnet/minecraft/world/level/block/Rotation;>;Lnet/minecraft/util/StringRepresentable;"), annotations: &[] },
    record: &[],
};
