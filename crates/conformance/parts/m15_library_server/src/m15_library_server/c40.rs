#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/nbt/EndTag", "INSTANCE", "Lnet/minecraft/nbt/EndTag;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l13j: i64 = 0i64;
let mut l15a: Ref = None;
let mut l15j: i64 = 0i64;
let mut l16f: f32 = 0f32;
let mut l17a: Ref = None;
let mut l17f: f32 = 0f32;
let mut l17j: i64 = 0i64;
let mut l18d: f64 = 0f64;
let mut l18f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l20a: Ref = None;
let mut l20d: f64 = 0f64;
let mut l21a: Ref = None;
let mut l22a: Ref = None;
let mut l22d: f64 = 0f64;
let mut l23a: Ref = None;
let mut l24a: Ref = None;
let mut l25a: Ref = None;
let mut l26a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 10; continue 'run;
}
10 => {
s0a = l3a.clone();
s1i = l4i;
s0i = calcite_modkit::jdk::type_switch(rt, &[calcite_modkit::jdk::Label::Class("net/minecraft/nbt/EndTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ByteTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ShortTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/IntTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/LongTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/FloatTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/DoubleTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ByteArrayTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/StringTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ListTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/CompoundTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/IntArrayTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/LongArrayTag")], &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = match s0i { 0i32 => 94, 1i32 => 109, 2i32 => 154, 3i32 => 199, 4i32 => 244, 5i32 => 289, 6i32 => 335, 7i32 => 381, 8i32 => 404, 9i32 => 432, 10i32 => 448, 11i32 => 464, 12i32 => 487, _ => 84 }; continue 'run;
}
84 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
94 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/EndTag")?;
l5a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "empty", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 510; continue 'run;
}
109 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ByteTag")?;
l6a = s0a.take();
s0a = l6a.clone();
s0i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteTag", "value", "()B", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l8i = s0i;
s0i = l8i;
l9i = s0i;
s0i = 1i32;
if s0i == 0 { pc = 137; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0i = l8i;
l7i = s0i;
pc = 143; continue 'run;
}
137 => {
s0i = 2i32;
l4i = s0i;
pc = 10; continue 'run;
}
143 => {
s0a = l1a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createByte", "(B)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 510; continue 'run;
}
154 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ShortTag")?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/ShortTag", "value", "()S", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l10i = s0i;
s0i = l10i;
l11i = s0i;
s0i = 1i32;
if s0i == 0 { pc = 182; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0i = l10i;
l9i = s0i;
pc = 188; continue 'run;
}
182 => {
s0i = 3i32;
l4i = s0i;
pc = 10; continue 'run;
}
188 => {
s0a = l1a.clone();
s1i = l9i;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createShort", "(S)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 510; continue 'run;
}
199 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/IntTag")?;
l10a = s0a.take();
s0a = l10a.clone();
s0i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/IntTag", "value", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
l12i = s0i;
s0i = l12i;
l13i = s0i;
s0i = 1i32;
if s0i == 0 { pc = 227; continue 'run; }
pc = 220; continue 'run;
}
220 => {
s0i = l12i;
l11i = s0i;
pc = 233; continue 'run;
}
227 => {
s0i = 4i32;
l4i = s0i;
pc = 10; continue 'run;
}
233 => {
s0a = l1a.clone();
s1i = l11i;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createInt", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 510; continue 'run;
}
244 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongTag")?;
l12a = s0a.take();
s0a = l12a.clone();
s0j = match rt.invoke(Call::Virtual, "net/minecraft/nbt/LongTag", "value", "()J", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
l15j = s0j;
s0j = l15j;
l17j = s0j;
s0i = 1i32;
if s0i == 0 { pc = 272; continue 'run; }
pc = 265; continue 'run;
}
265 => {
s0j = l15j;
l13j = s0j;
pc = 278; continue 'run;
}
272 => {
s0i = 5i32;
l4i = s0i;
pc = 10; continue 'run;
}
278 => {
s0a = l1a.clone();
s1j = l13j;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createLong", "(J)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
pc = 510; continue 'run;
}
289 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/FloatTag")?;
l15a = s0a.take();
s0a = l15a.clone();
s0f = match rt.invoke(Call::Virtual, "net/minecraft/nbt/FloatTag", "value", "()F", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.f();
l17f = s0f;
s0f = l17f;
l18f = s0f;
s0i = 1i32;
if s0i == 0 { pc = 317; continue 'run; }
pc = 310; continue 'run;
}
310 => {
s0f = l17f;
l16f = s0f;
pc = 324; continue 'run;
}
317 => {
s0i = 6i32;
l4i = s0i;
pc = 10; continue 'run;
}
324 => {
s0a = l1a.clone();
s1f = l16f;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createFloat", "(F)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
pc = 510; continue 'run;
}
335 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/DoubleTag")?;
l17a = s0a.take();
s0a = l17a.clone();
s0d = match rt.invoke(Call::Virtual, "net/minecraft/nbt/DoubleTag", "value", "()D", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.d();
l20d = s0d;
s0d = l20d;
l22d = s0d;
s0i = 1i32;
if s0i == 0 { pc = 363; continue 'run; }
pc = 356; continue 'run;
}
356 => {
s0d = l20d;
l18d = s0d;
pc = 370; continue 'run;
}
363 => {
s0i = 7i32;
l4i = s0i;
pc = 10; continue 'run;
}
370 => {
s0a = l1a.clone();
s1d = l18d;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createDouble", "(D)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
pc = 510; continue 'run;
}
381 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ByteArrayTag")?;
l20a = s0a.take();
s0a = l1a.clone();
s1a = l20a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteArrayTag", "getAsByteArray", "()[B", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteBuffer", "wrap", "([B)Ljava/nio/ByteBuffer;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createByteList", "(Ljava/nio/ByteBuffer;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 510; continue 'run;
}
404 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l21a = s0a.take();
s0a = l21a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.r();
l23a = s0a.take();
s0a = l23a.clone();
l22a = s0a.take();
s0a = l1a.clone();
s1a = l22a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createString", "(Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 510; continue 'run;
}
432 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ListTag")?;
l23a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l23a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "convertList", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 510; continue 'run;
}
448 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l24a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l24a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "convertMap", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 510; continue 'run;
}
464 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/IntArrayTag")?;
l25a = s0a.take();
s0a = l1a.clone();
s1a = l25a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntArrayTag", "getAsIntArray", "()[I", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([I)Ljava/util/stream/IntStream;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createIntList", "(Ljava/util/stream/IntStream;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 510; continue 'run;
}
487 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongArrayTag")?;
l26a = s0a.take();
s0a = l1a.clone();
s1a = l26a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "getAsLongArray", "()[J", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([J)Ljava/util/stream/LongStream;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createLongList", "(Ljava/util/stream/LongStream;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 510; continue 'run;
}
510 => {
return Ok(Value::R(s0a.clone()));
}
511 => {
l3a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
1073741830 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 511; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: ::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m97, descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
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
let mut s0d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.init("net/minecraft/nbt/DoubleTag").and_then(|()| rt.enter(crate::m15_library_server::c11::m1, &[Value::D(s0d)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.init("net/minecraft/nbt/ByteTag").and_then(|()| rt.enter(crate::m15_library_server::c4::m1, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.init("net/minecraft/nbt/ShortTag").and_then(|()| rt.enter(crate::m15_library_server::c47::m1, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.init("net/minecraft/nbt/IntTag").and_then(|()| rt.enter(crate::m15_library_server::c20::m1, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l1j;
s0a = rt.init("net/minecraft/nbt/LongTag").and_then(|()| rt.enter(crate::m15_library_server::c28::m1, &[Value::J(s0j)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0a = rt.init("net/minecraft/nbt/FloatTag").and_then(|()| rt.enter(crate::m15_library_server::c15::m1, &[Value::F(s0f)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l1d;
s0a = rt.init("net/minecraft/nbt/DoubleTag").and_then(|()| rt.enter(crate::m15_library_server::c11::m1, &[Value::D(s0d)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getNumberValue", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m96, descriptor: "(Ljava/lang/Number;)Ljava/lang/Boolean;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.init("net/minecraft/nbt/ByteTag").and_then(|()| rt.enter(crate::m15_library_server::c4::m2, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l4a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m95, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
35 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 35; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(crate::m15_library_server::c77::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/NbtOps").and_then(|()| rt.enter(crate::m15_library_server::c40::m38, &[Value::R(s0a.clone())]))?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m94, descriptor: "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/NbtOps$ListCollector;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m92, descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/NbtOps").and_then(|()| rt.enter(crate::m15_library_server::c40::m38, &[Value::R(s0a.clone())]))?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m91, descriptor: "(Ljava/util/List;Lnet/minecraft/nbt/NbtOps$ListCollector;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m89, descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/EndTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m88, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 52; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
l4a = s0a.take();
pc = 63; continue 'run;
}
52 => {
s0a = l2a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m87, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
63 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 84; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "shallowCopy", "()Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone())])?.r();
pc = 91; continue 'run;
}
84 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
pc = 91; continue 'run;
}
91 => {
l5a = s0a.take();
s0a = l5a.clone();
s1a = l4a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
108 => {
l6a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l6a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 108; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/EndTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m86, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapLike", "entries", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 67; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "empty", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 62; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "emptyMap", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
67 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 88; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "shallowCopy", "()Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone())])?.r();
pc = 95; continue 'run;
}
88 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
pc = 95; continue 'run;
}
95 => {
l4a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s2a = l4a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m15_library_server::c40::m85, descriptor: "(Ljava/util/List;Lnet/minecraft/nbt/CompoundTag;Lcom/mojang/datafixers/util/Pair;)V", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
rt.invoke(Call::Interface, "java/util/Iterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 144; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = l5a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m84, descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l4a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
144 => {
s0a = l4a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/EndTag"));
if s0i != 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m83, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "empty", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "emptyMap", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "shallowCopy", "()Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone())])?.r();
pc = 83; continue 'run;
}
76 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
pc = 83; continue 'run;
}
83 => {
l3a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 106; continue 'run;
}
106 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 199; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l7a = s0a.take();
s0a = l7a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 186; continue 'run; }
pc = 148; continue 'run;
}
148 => {
s0a = l7a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l8a = s0a.take();
s0a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l10a = s0a.take();
s0a = l10a.clone();
l9a = s0a.take();
s0a = l3a.clone();
s1a = l9a.clone();
s2a = l6a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 196; continue 'run;
}
186 => {
s0a = l4a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 196; continue 'run;
}
196 => {
pc = 106; continue 'run;
}
199 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 221; continue 'run; }
pc = 209; continue 'run;
}
209 => {
s0a = l4a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m82, descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
221 => {
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
226 => {
l5a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 226; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/nbt/NbtOps", name: "lambda$getMapValues$0", descriptor: "(Ljava/util/Map$Entry;)Lcom/mojang/datafixers/util/Pair;" }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m80, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/NbtOps$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
rt.enter(crate::m15_library_server::c33::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m77, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m15_library_server::c40::m76, descriptor: "(Lnet/minecraft/nbt/CompoundTag;Lcom/mojang/datafixers/util/Pair;)V", is_static: true }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "java/util/stream/Stream", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CollectionTag"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CollectionTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/CollectionTag", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
22 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m75, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CollectionTag"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CollectionTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Interface, owner: "java/lang/Iterable", name: "forEach", descriptor: "(Ljava/util/function/Consumer;)V" }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m74, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/ByteArrayTag"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ByteArrayTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteArrayTag", "getAsByteArray", "()[B", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/nio/ByteBuffer", "wrap", "([B)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c124::m31, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "duplicate", "()Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "clear", "()Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.new_array(b'B', s0i)?;
l3a = s0a.take();
s0a = l2a.clone();
s1i = 0i32;
s2a = l3a.clone();
s3i = 0i32;
s4a = l3a.clone();
s4i = rt.array_length(&s4a)?;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "get", "(I[BII)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?.r();
s0a = rt.new_object("net/minecraft/nbt/ByteArrayTag")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.enter(crate::m15_library_server::c1::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/IntArrayTag"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/IntArrayTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntArrayTag", "getAsIntArray", "()[I", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([I)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c124::m33, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/IntArrayTag")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "toArray", "()[I", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/LongArrayTag"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongArrayTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "getAsLongArray", "()[J", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([J)Ljava/util/stream/LongStream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c124::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/LongArrayTag")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/stream/LongStream", "toArray", "()[J", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c25::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/ListTag")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.invoke(Call::Static, "net/minecraft/util/Util", "toMutableList", "()Ljava/util/stream/Collector;", &[])?.r();
s2a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/util/List")?;
rt.enter(crate::m15_library_server::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
s0a = Some(rt.intern("NBT"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/NbtOps$NbtRecordBuilder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m15_library_server::c39::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/EndTag"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("net/minecraft/nbt/NbtOps$GenericListCollector")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c35::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CollectionTag"));
if s0i == 0 { pc = 197; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CollectionTag")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "net/minecraft/nbt/CollectionTag", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = rt.new_object("net/minecraft/nbt/NbtOps$GenericListCollector")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c35::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l1a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
s1i = l3i;
s0i = calcite_modkit::jdk::type_switch(rt, &[calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ListTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/ByteArrayTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/IntArrayTag"), calcite_modkit::jdk::Label::Class("net/minecraft/nbt/LongArrayTag")], &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = match s0i { 0i32 => 106, 1i32 => 127, 2i32 => 151, 3i32 => 175, _ => 96 }; continue 'run;
}
96 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
106 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ListTag")?;
l4a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/NbtOps$GenericListCollector")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m15_library_server::c35::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 196; continue 'run;
}
127 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ByteArrayTag")?;
l5a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/NbtOps$ByteListCollector")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteArrayTag", "getAsByteArray", "()[B", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c34::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 196; continue 'run;
}
151 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/IntArrayTag")?;
l6a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/NbtOps$IntListCollector")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntArrayTag", "getAsIntArray", "()[I", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c36::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 196; continue 'run;
}
175 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongArrayTag")?;
l7a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/NbtOps$LongListCollector")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "getAsLongArray", "()[J", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c38::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 196; continue 'run;
}
196 => {
return Ok(Value::R(s0a.clone()));
}
197 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createLongList", "(Ljava/util/stream/LongStream;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getLongStream", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createIntList", "(Ljava/util/stream/IntStream;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getIntStream", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createByteList", "(Ljava/nio/ByteBuffer;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getByteBuffer", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createList", "(Ljava/util/stream/Stream;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getList", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getStream", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getMap", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createMap", "(Ljava/util/stream/Stream;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getMapValues", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "mergeToMap", "(Lnet/minecraft/nbt/Tag;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "mergeToMap", "(Lnet/minecraft/nbt/Tag;Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s3a = l3a.clone();
s3a = rt.check_cast(s3a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "mergeToMap", "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "mergeToList", "(Lnet/minecraft/nbt/Tag;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "mergeToList", "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createString", "(Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getStringValue", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createBoolean", "(Z)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getBooleanValue", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createDouble", "(D)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createFloat", "(F)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createLong", "(J)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createInt", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createShort", "(S)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createByte", "(B)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createNumeric", "(Ljava/lang/Number;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "getNumberValue", "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "convertTo", "(Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/nbt/Tag;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "empty", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Not a list: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Not a list"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getSecond", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 85; continue 'run;
}
51 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("Cannot create map with non-string key: \u{1}", &[], &[(b'L', Value::R(s2a.clone()))])?;
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
l5a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
85 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Not a map: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Not a map: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps", "createString", "(Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("some keys are not strings: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("mergeToMap called with not a map: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("some keys are not strings: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 35; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
l4a = s0a.take();
pc = 44; continue 'run;
}
35 => {
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
44 => {
s0a = l1a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getSecond", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 78; continue 'run;
}
61 => {
l5a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
78 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 61; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("mergeToMap called with not a map: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("key is not a string: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("mergeToMap called with not a map: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m90, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("mergeToList called with not a list: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/NbtOps$ListCollector", "acceptAll", "(Ljava/lang/Iterable;)Lnet/minecraft/nbt/NbtOps$ListCollector;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/NbtOps$ListCollector", "result", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m93, descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("mergeToList called with not a list: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/NbtOps$ListCollector", "accept", "(Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/NbtOps$ListCollector;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/NbtOps$ListCollector", "result", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Not a string"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m96(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 1i32;
pc = 14; continue 'run;
}
13 => {
s0i = 0i32;
pc = 14; continue 'run;
}
14 => {
s0a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m97(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c40::m98, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(::calcite_conformance_m9_library_datafixerupper::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Not a number"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/NbtOps")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c40::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/nbt/NbtOps", "INSTANCE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/NbtOps",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/DynamicOps"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyList", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyMap", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "convertTo", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/nbt/Tag;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TU;>;Lnet/minecraft/nbt/Tag;)TU;"), annotations: &[] }, default: None },
        MethodInfo { name: "getNumberValue", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNumeric", descriptor: "(Ljava/lang/Number;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createByte", descriptor: "(B)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createShort", descriptor: "(S)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createInt", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createLong", descriptor: "(J)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFloat", descriptor: "(F)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createDouble", descriptor: "(D)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBooleanValue", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createBoolean", descriptor: "(Z)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStringValue", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createString", descriptor: "(Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToList", descriptor: "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeToList", descriptor: "(Lnet/minecraft/nbt/Tag;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;Ljava/util/List<Lnet/minecraft/nbt/Tag;>;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Lnet/minecraft/nbt/Tag;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;Lcom/mojang/serialization/MapLike<Lnet/minecraft/nbt/Tag;>;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Lnet/minecraft/nbt/Tag;Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;Ljava/util/Map<Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;>;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMapValues", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMapEntries", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/function/Consumer<Ljava/util/function/BiConsumer<Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMap", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Lcom/mojang/serialization/MapLike<Lnet/minecraft/nbt/Tag;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createMap", descriptor: "(Ljava/util/stream/Stream;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/Tag;>;>;)Lnet/minecraft/nbt/Tag;"), annotations: &[] }, default: None },
        MethodInfo { name: "getStream", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lnet/minecraft/nbt/Tag;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/function/Consumer<Ljava/util/function/Consumer<Lnet/minecraft/nbt/Tag;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getByteBuffer", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/nio/ByteBuffer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createByteList", descriptor: "(Ljava/nio/ByteBuffer;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIntStream", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/stream/IntStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createIntList", descriptor: "(Ljava/util/stream/IntStream;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLongStream", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult<Ljava/util/stream/LongStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createLongList", descriptor: "(Ljava/util/stream/LongStream;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createList", descriptor: "(Ljava/util/stream/Stream;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<Lnet/minecraft/nbt/Tag;>;)Lnet/minecraft/nbt/Tag;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Lnet/minecraft/nbt/Tag;Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapBuilder", descriptor: "()Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/RecordBuilder<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createCollector", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/util/Optional;", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lnet/minecraft/nbt/Tag;)Ljava/util/Optional<Lnet/minecraft/nbt/NbtOps$ListCollector;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createLongList", descriptor: "(Ljava/util/stream/LongStream;)Ljava/lang/Object;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLongStream", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createIntList", descriptor: "(Ljava/util/stream/IntStream;)Ljava/lang/Object;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIntStream", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createByteList", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/lang/Object;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getByteBuffer", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createList", descriptor: "(Ljava/util/stream/Stream;)Ljava/lang/Object;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStream", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMap", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createMap", descriptor: "(Ljava/util/stream/Stream;)Ljava/lang/Object;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMapEntries", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMapValues", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Ljava/lang/Object;Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToMap", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToList", descriptor: "(Ljava/lang/Object;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeToList", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createString", descriptor: "(Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStringValue", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createBoolean", descriptor: "(Z)Ljava/lang/Object;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBooleanValue", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createDouble", descriptor: "(D)Ljava/lang/Object;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFloat", descriptor: "(F)Ljava/lang/Object;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createLong", descriptor: "(J)Ljava/lang/Object;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createInt", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createShort", descriptor: "(S)Ljava/lang/Object;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createByte", descriptor: "(B)Ljava/lang/Object;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNumeric", descriptor: "(Ljava/lang/Number;)Ljava/lang/Object;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNumberValue", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "convertTo", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyList", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyMap", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getList$0", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getStream$0", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createMap$0", descriptor: "(Lnet/minecraft/nbt/CompoundTag;Lcom/mojang/datafixers/util/Pair;)V", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMap$0", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapEntries$1", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapEntries$0", descriptor: "(Lnet/minecraft/nbt/CompoundTag;Ljava/util/function/BiConsumer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapValues$1", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapValues$0", descriptor: "(Ljava/util/Map$Entry;)Lcom/mojang/datafixers/util/Pair;", is_static: false, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$6", descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$5", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$4", descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$3", descriptor: "(Ljava/util/List;Lnet/minecraft/nbt/CompoundTag;Lcom/mojang/datafixers/util/Pair;)V", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$2", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$1", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToMap$0", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$4", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$5", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$3", descriptor: "(Ljava/util/List;Lnet/minecraft/nbt/NbtOps$ListCollector;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$1", descriptor: "(Lnet/minecraft/nbt/Tag;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$2", descriptor: "(Lnet/minecraft/nbt/Tag;)Ljava/lang/String;", is_static: true, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mergeToList$0", descriptor: "(Lnet/minecraft/nbt/Tag;Lnet/minecraft/nbt/NbtOps$ListCollector;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getStringValue$0", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getBooleanValue$0", descriptor: "(Ljava/lang/Number;)Ljava/lang/Boolean;", is_static: true, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getNumberValue$0", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getNumberValue$1", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INSTANCE", descriptor: "Lnet/minecraft/nbt/NbtOps;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] },
    record: &[],
};
