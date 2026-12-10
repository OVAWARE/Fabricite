#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m7_library_fastutil::c10162::m1"), &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = rt.invoke(Call::Static, "java/util/stream/Stream", "builder", "()Ljava/util/stream/Stream$Builder;", &[])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapLike", "entries", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/mojang/datafixers/util/Unit", "INSTANCE", "Lcom/mojang/datafixers/util/Unit;")?.r();
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m2, &[]))?.r();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/codecs/BaseMapCodec", name: "lambda$decode$3", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lit/unimi/dsi/fastutil/objects/Object2ObjectMap;Ljava/util/stream/Stream$Builder;Lcom/mojang/serialization/DataResult;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]);
s3a = rt.make_lambda("java/util/function/BinaryOperator", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m6, descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "reduce", "(Ljava/lang/Object;Ljava/util/function/BiFunction;Ljava/util/function/BinaryOperator;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c570::m19"), &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "build", "()Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createMap", "(Ljava/util/stream/Stream;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m5, descriptor: "(Ljava/util/Map;Lcom/mojang/datafixers/util/Unit;)Ljava/util/Map;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "setPartial", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l7a.clone();
s1a = rt.make_lambda("java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m4, descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "mapError", "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 13; continue 'run;
}
13 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 83; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/BaseMapCodec", "keyCodec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s3a = l5a.clone();
s3a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/BaseMapCodec", "elementCodec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s4a = l5a.clone();
s4a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/RecordBuilder", "add", "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 13; continue 'run;
}
83 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1} missed input: \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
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
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m7, descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Unit;)Lcom/mojang/datafixers/util/Unit;", is_static: true }, vec![]);
s2a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/BaseMapCodec", "keyCodec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/BaseMapCodec", "elementCodec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getSecond", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
s0a = l6a.clone();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c143::m10, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![]);
s2a = l7a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "resultOrPartial", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l9a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 138; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l2a.clone();
s1a = l9a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/mojang/datafixers/util/Pair")?;
s1a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l9a.clone();
s2a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/mojang/datafixers/util/Pair")?;
s2a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getSecond", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 138; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l3a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l4a.clone();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m11, descriptor: "(Lcom/mojang/datafixers/util/Unit;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Unit;", is_static: true }, vec![]);
s2a = l9a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m10, descriptor: "(Ljava/util/Optional;)Ljava/lang/String;", is_static: true }, vec![Value::R(s2a.clone())]);
s2a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
138 => {
s0a = l8a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "isError", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 157; continue 'run; }
pc = 148; continue 'run;
}
148 => {
s0a = l3a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 157; continue 'run;
}
157 => {
s0a = l4a.clone();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c16::m9, descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Unit;", is_static: true }, vec![]);
s2a = l8a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Pair")?;
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Duplicate entry for key: '\u{1}'", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/BaseMapCodec",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "keyCodec", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/Codec<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "elementCodec", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/Codec<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lcom/mojang/serialization/MapLike<TT;>;)Lcom/mojang/serialization/DataResult<Ljava/util/Map<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/util/Map;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;Lcom/mojang/serialization/DynamicOps<TT;>;Lcom/mojang/serialization/RecordBuilder<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$7", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$6", descriptor: "(Ljava/util/Map;Lcom/mojang/datafixers/util/Unit;)Ljava/util/Map;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$5", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$4", descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Unit;)Lcom/mojang/datafixers/util/Unit;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$3", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lit/unimi/dsi/fastutil/objects/Object2ObjectMap;Ljava/util/stream/Stream$Builder;Lcom/mojang/serialization/DataResult;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$2", descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Unit;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$1", descriptor: "(Ljava/util/Optional;)Ljava/lang/String;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$0", descriptor: "(Lcom/mojang/datafixers/util/Unit;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Unit;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
