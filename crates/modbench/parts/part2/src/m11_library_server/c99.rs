#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/UUID")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2i = rt.array_load(&s2a, s3i)?.i();
s2j = s2i as i64;
s3i = 32i32;
s2j = s2j.wrapping_shl(s3i as u32);
s3a = l0a.clone();
s4i = 1i32;
s3i = rt.array_load(&s3a, s4i)?.i();
s3j = s3i as i64;
s4j = 4294967295i64;
s3j = s3j & s4j;
s2j = s2j | s3j;
s3a = l0a.clone();
s4i = 2i32;
s3i = rt.array_load(&s3a, s4i)?.i();
s3j = s3i as i64;
s4i = 32i32;
s3j = s3j.wrapping_shl(s4i as u32);
s4a = l0a.clone();
s5i = 3i32;
s4i = rt.array_load(&s4a, s5i)?.i();
s4j = s4i as i64;
s5j = 4294967295i64;
s4j = s4j & s5j;
s3j = s3j | s4j;
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/util/UUID", "getMostSignificantBits", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/util/UUID", "getLeastSignificantBits", "()J", &[Value::R(s0a.clone())])?.j();
l3j = s0j;
s0j = l1j;
s1j = l3j;
s0a = rt.init("net/minecraft/core/UUIDUtil").and_then(|()| rt.enter(crate::m11_library_server::c99::m3, &[Value::J(s0j), Value::J(s1j)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0j = args.get(0).map_or(0i64, |value| value.j());
    l2j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 4i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3j = l0j;
s4i = 32i32;
s3j = s3j.wrapping_shr(s4i as u32);
s3i = s3j as i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3j = l0j;
s3i = s3j as i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3j = l2j;
s4i = 32i32;
s3j = s3j.wrapping_shr(s4i as u32);
s3i = s3j as i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3j = l2j;
s3i = s3j as i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Static, "com/mojang/util/UndashedUuid", "fromStringLenient", "(Ljava/lang/String;)Ljava/util/UUID;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c88::m2"), &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m4"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m9, descriptor: "(Ljava/lang/String;Ljava/lang/IllegalArgumentException;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/IllegalArgumentException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Invalid UUID \u{1}: \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Static, "java/util/UUID", "fromString", "(Ljava/lang/String;)Ljava/util/UUID;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c88::m2"), &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m4"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m11, descriptor: "(Ljava/lang/String;Ljava/lang/IllegalArgumentException;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/IllegalArgumentException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Invalid UUID \u{1}: \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("net/minecraft/core/UUIDUtil").and_then(|()| rt.enter(crate::m11_library_server::c99::m2, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([I)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 4i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m87, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m1, descriptor: "([I)Ljava/util/UUID;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "INT_STREAM", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m13, descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m12, descriptor: "(Ljava/util/UUID;)Ljava/util/stream/IntStream;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m16"), &[Value::R(s0a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c979::m7"), descriptor: "(Ljava/lang/Iterable;)Ljava/util/HashSet;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c722::m3"), descriptor: "(Ljava/lang/Iterable;)Ljava/util/ArrayList;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "CODEC_SET", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m16"), &[Value::R(s0a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c979::m13"), descriptor: "(Ljava/lang/Iterable;)Ljava/util/LinkedHashSet;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c722::m3"), descriptor: "(Ljava/lang/Iterable;)Ljava/util/ArrayList;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "CODEC_LINKED_SET", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m10, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/util/UUID", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "STRING_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c99::m8, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "com/mojang/util/UndashedUuid", name: "toString", descriptor: "(Ljava/util/UUID;)Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "AUTHLIB_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/core/UUIDUtil", "STRING_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/core/UUIDUtil", "LENIENT_CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/UUIDUtil$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c98::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/core/UUIDUtil", "STREAM_CODEC", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/UUIDUtil",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uuidFromIntArray", descriptor: "([I)Ljava/util/UUID;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uuidToIntArray", descriptor: "(Ljava/util/UUID;)[I", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leastMostToIntArray", descriptor: "(JJ)[I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uuidToByteArray", descriptor: "(Ljava/util/UUID;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readUUID", descriptor: "(Lcom/mojang/serialization/Dynamic;)Ljava/util/UUID;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/mojang/serialization/Dynamic<*>;)Ljava/util/UUID;"), annotations: &[] }, default: None },
        MethodInfo { name: "createOfflinePlayerUUID", descriptor: "(Ljava/lang/String;)Ljava/util/UUID;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createOfflineProfile", descriptor: "(Ljava/lang/String;)Lcom/mojang/authlib/GameProfile;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$5", descriptor: "(Ljava/lang/String;Ljava/lang/IllegalArgumentException;)Ljava/lang/String;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Ljava/lang/String;Ljava/lang/IllegalArgumentException;)Ljava/lang/String;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/util/UUID;)Ljava/util/stream/IntStream;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "CODEC_SET", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/Set<Ljava/util/UUID;>;>;"), annotations: &[] } }, FieldInfo { name: "CODEC_LINKED_SET", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/Set<Ljava/util/UUID;>;>;"), annotations: &[] } }, FieldInfo { name: "STRING_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "AUTHLIB_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "LENIENT_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "UUID_BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "UUID_PREFIX_OFFLINE_PLAYER", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("OfflinePlayer:")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
