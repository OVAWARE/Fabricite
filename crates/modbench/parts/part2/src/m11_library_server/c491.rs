#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "PASSTHROUGH", "Lcom/mojang/serialization/Codec;")?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m167, descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/Dynamic;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m166, descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/Dynamic;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 1i64;
s1i = l0i;
s2i = 4i32;
s1i = s1i.wrapping_mul(s2i);
s0j = s0j.wrapping_shl(s1i as u32);
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
l1j = s0j;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1i = l0i;
s2j = l1j;
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m140, descriptor: "(IJLjava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::I(s1i), Value::J(s2j)]);
s2i = l0i;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m139, descriptor: "(ILjava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![Value::I(s2i)]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m123, descriptor: "(Ljava/util/function/IntFunction;Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l0a.clone();
s3i = l2i;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m121, descriptor: "(Ljava/util/function/ToIntFunction;ILjava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s2a.clone()), Value::I(s3i)]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "flatXmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/util/ExtraCodecs$2")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
rt.enter(crate::m11_library_server::c482::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1i = l0i;
s2i = l1i;
s3a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m112, descriptor: "(IILjava/util/function/Function;Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut l2j: i64 = 0i64;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0j = args.get(0).map_or(0i64, |value| value.j());
    l2j = args.get(1).map_or(0i64, |value| value.j());
    l4a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "LONG", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1j = l0j;
s2j = l2j;
s3a = l4a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m107, descriptor: "(JJLjava/util/function/Function;Ljava/lang/Long;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::J(s1j), Value::J(s2j), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1f = l0f;
s2f = l1f;
s3a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m102, descriptor: "(FFLjava/util/function/Function;Ljava/lang/Float;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1f = l0f;
s2f = l1f;
s3a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m100, descriptor: "(FFLjava/util/function/Function;Ljava/lang/Float;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m86, descriptor: "(Ljava/time/format/DateTimeFormatter;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l0a.clone();
s3a = s2a.clone(); 
s3a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/time/format/DateTimeFormatter", name: "format", descriptor: "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/String;" }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m62, descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c22::m10"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m49, descriptor: "(Ljava/util/function/Function;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Enum", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = match rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/Enum") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m50, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 14; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("No value with id: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 39; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
s0i = rt.init("net/minecraft/util/StringUtil").and_then(|()| rt.enter(crate::m11_library_server::c581::m8, &[Value::I(s0i)]))?.i();
if s0i != 0 { pc = 33; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l2i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m52, descriptor: "(C)Ljava/lang/String;", is_static: true }, vec![Value::I(s0i)]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.concat("Disallowed chat character: '\u{1}'", &[], &[(b'C', Value::I(s0i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = match rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m50, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
l1a = s0a.take();
s0a = l1a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/net/URISyntaxException", name: "getMessage", descriptor: "()Ljava/lang/String;" }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/URISyntaxException") { s0a = Some(thrown.0); pc = 8; continue 'run; } return Err(thrown); }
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
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m31, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m55, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Invalid string to use as a resource path element: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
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
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "codePoints", "()Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "toArray", "()[I", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i == s1i { pc = 26; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m59, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l1a.clone();
s1i = 0i32;
s0i = rt.array_load(&s0a, s1i)?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Expected one codepoint, got: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m61, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
pc = 22; continue 'run;
}
18 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Expected non-empty string"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = Some(rt.intern("id"));
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/authlib/GameProfile", name: "id", descriptor: "()Ljava/util/UUID;" }, vec![]);
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.get_static("net/minecraft/util/ExtraCodecs", "PLAYER_NAME", "Lcom/mojang/serialization/Codec;")?.r();
s3a = Some(rt.intern("name"));
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/authlib/GameProfile", name: "name", descriptor: "()Ljava/lang/String;" }, vec![]);
s2a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.get_static("net/minecraft/util/ExtraCodecs", "PROPERTY_MAP", "Lcom/mojang/serialization/Codec;")?.r();
s4a = Some(rt.intern("properties"));
s5a = rt.get_static("com/mojang/authlib/properties/PropertyMap", "EMPTY", "Lcom/mojang/authlib/properties/PropertyMap;")?.r();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/authlib/GameProfile", name: "properties", descriptor: "()Lcom/mojang/authlib/properties/PropertyMap;" }, vec![]);
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", "group", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P3;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = l1a.clone();
s2a = rt.make_lambda("com/mojang/datafixers/util/Function3", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Construct { owner: "com/mojang/authlib/GameProfile", descriptor: "(Ljava/util/UUID;Ljava/lang/String;Lcom/mojang/authlib/properties/PropertyMap;)V" }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/Products$P3", "apply", "(Lcom/mojang/datafixers/kinds/Applicative;Lcom/mojang/datafixers/util/Function3;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("net/minecraft/util/StringUtil").and_then(|()| rt.enter(crate::m11_library_server::c581::m9, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m64, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Player name contained disallowed characters: '\u{1}'", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/authlib/properties/PropertyMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toList", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/mojang/datafixers/util/Either").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c165::m11"), &[Value::R(s0a.clone())]))?.r();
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
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/ImmutableMultimap").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c590::m6"), &[]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c491::m68, descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/util/Map;)V", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Either", "ifLeft", "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c491::m67, descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/util/List;)V", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Either", "ifRight", "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.new_object("com/mojang/authlib/properties/PropertyMap")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "build", "()Lcom/google/common/collect/ImmutableMultimap;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "com/mojang/authlib/properties/PropertyMap", "<init>", "(Lcom/google/common/collect/Multimap;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/authlib/properties/Property")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/authlib/properties/Property", "name", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 7; continue 'run;
}
39 => {
return Ok(Value::Void);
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c491::m69, descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/lang/String;Ljava/util/List;)V", is_static: true }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "java/util/Map", "forEach", "(Ljava/util/function/BiConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.new_object("com/mojang/authlib/properties/Property")?;
s3a = s2a.clone(); 
s4a = l1a.clone();
s5a = l4a.clone();
rt.invoke(Call::Special, "com/mojang/authlib/properties/Property", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 7; continue 'run;
}
46 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 16i32;
if s0i <= s1i { pc = 23; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m71, descriptor: "(Ljava/util/Map;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
pc = 27; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.concat("Cannot have more than 16 properties, but was \u{1}", &[], &[(b'I', Value::I(s0i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 64i32;
s1a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m64"), &[Value::I(s1i)]))?.r();
s2a = Some(rt.intern("name"));
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/authlib/properties/Property", name: "name", descriptor: "()Ljava/lang/String;" }, vec![]);
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = 32767i32;
s2a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m64"), &[Value::I(s2i)]))?.r();
s3a = Some(rt.intern("value"));
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/authlib/properties/Property", name: "value", descriptor: "()Ljava/lang/String;" }, vec![]);
s2a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = 1024i32;
s3a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m64"), &[Value::I(s3i)]))?.r();
s4a = Some(rt.intern("signature"));
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m74, descriptor: "(Lcom/mojang/authlib/properties/Property;)Ljava/util/Optional;", is_static: true }, vec![]);
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", "group", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P3;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.make_lambda("com/mojang/datafixers/util/Function3", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m73, descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Optional;)Lcom/mojang/authlib/properties/Property;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/Products$P3", "apply", "(Lcom/mojang/datafixers/kinds/Applicative;Lcom/mojang/datafixers/util/Function3;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/authlib/properties/Property")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
s5a = None;
s4a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/String")?;
rt.invoke(Call::Special, "com/mojang/authlib/properties/Property", "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
s0a = rt.invoke(Call::Virtual, "com/mojang/authlib/properties/Property", "signature", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/BitSet", "toLongArray", "()[J", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([J)Ljava/util/stream/LongStream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/LongStream", "toArray", "()[J", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/BitSet", "valueOf", "([J)Ljava/util/BitSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/OptionalLong", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/util/OptionalLong", "getAsLong", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 23; continue 'run;
}
20 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/util/OptionalLong", name: "of", descriptor: "(J)Ljava/util/OptionalLong;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/util/OptionalLong", name: "empty", descriptor: "()Ljava/util/OptionalLong;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/OptionalLong")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("#"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m9, &[Value::R(s0a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m81, descriptor: "(Lnet/minecraft/resources/Identifier;)Lnet/minecraft/util/ExtraCodecs$TagOrElementLocation;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 45; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m9, &[Value::R(s0a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m80, descriptor: "(Lnet/minecraft/resources/Identifier;)Lnet/minecraft/util/ExtraCodecs$TagOrElementLocation;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 45; continue 'run;
}
45 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/util/ExtraCodecs$TagOrElementLocation")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
rt.enter(crate::m11_library_server::c490::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m81(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/util/ExtraCodecs$TagOrElementLocation")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 1i32;
rt.enter(crate::m11_library_server::c490::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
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
s0a = rt.init("org/apache/commons/lang3/StringEscapeUtils").and_then(|()| rt.enter(calcite_modkit::linked!("m9_library_commons_lang3::c64::m13"), &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Base64", "getEncoder", "()Ljava/util/Base64$Encoder;", &[])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Base64$Encoder", "encodeToString", "([B)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = match rt.invoke(Call::Static, "java/util/Base64", "getDecoder", "()Ljava/util/Base64$Decoder;", &[]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "java/util/Base64$Decoder", "decode", "(Ljava/lang/String;)[B", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
l1a = s0a.take();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m85, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Malformed base64 string"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = match rt.invoke(Call::Virtual, "java/time/format/DateTimeFormatter", "parse", "(Ljava/lang/CharSequence;)Ljava/time/temporal/TemporalAccessor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
l2a = s0a.take();
s0a = l2a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Throwable", name: "getMessage", descriptor: "()Ljava/lang/String;" }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 9; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = match rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m88, descriptor: "(Ljava/lang/String;Ljava/util/regex/PatternSyntaxException;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/regex/PatternSyntaxException") { s0a = Some(thrown.0); pc = 8; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Virtual, "java/util/regex/PatternSyntaxException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Invalid regex pattern '\u{1}': \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be positive: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be non-negative: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1f = l0f;
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Float", "compareTo", "(Ljava/lang/Float;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i <= 0 { pc = 27; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l3a.clone();
s1f = l1f;
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Float", "compareTo", "(Ljava/lang/Float;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i > 0 { pc = 27; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m101, descriptor: "(Ljava/util/function/Function;Ljava/lang/Float;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m102(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1f = l0f;
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Float", "compareTo", "(Ljava/lang/Float;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i < 0 { pc = 27; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l3a.clone();
s1f = l1f;
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Float", "compareTo", "(Ljava/lang/Float;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i > 0 { pc = 27; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m103, descriptor: "(Ljava/util/function/Function;Ljava/lang/Float;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be positive: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m106(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be non-negative: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m107(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut l2j: i64 = 0i64;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0j = args.get(0).map_or(0i64, |value| value.j());
    l2j = args.get(1).map_or(0i64, |value| value.j());
    l4a = args.get(2).map_or(None, |value| value.r());
    l5a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l5a.clone();
s1j = l0j;
s1a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s1j)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Long", "compareTo", "(Ljava/lang/Long;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0j = s0i as i64;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 36; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l5a.clone();
s1j = l2j;
s1a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s1j)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Long", "compareTo", "(Ljava/lang/Long;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0j = s0i as i64;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 36; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l5a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l4a.clone();
s1a = l5a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m108, descriptor: "(Ljava/util/function/Function;Ljava/lang/Long;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m108(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be positive: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Value must be non-negative: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l0i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "compareTo", "(Ljava/lang/Integer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i < 0 { pc = 27; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l3a.clone();
s1i = l1i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "compareTo", "(Ljava/lang/Integer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i > 0 { pc = 27; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m113, descriptor: "(Ljava/util/function/Function;Ljava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m121(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = l1i;
if s0i != s1i { pc = 25; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m122, descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
pc = 32; continue 'run;
}
25 => {
s0i = l3i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
pc = 32; continue 'run;
}
32 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m122(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Element with unknown id: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m123(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m124, descriptor: "(Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m125, descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Unknown element id: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m135(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 255i32;
if s0i <= s1i { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m136, descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
20 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "byteValue", "()B", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m136(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Unsigned byte was too large: \u{1} > 255", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m137(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m52, &[Value::F(s0f), Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m138(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s3a.clone())])?.f();
s0i = rt.init("net/minecraft/util/ARGB").and_then(|()| rt.enter(crate::m11_library_server::c421::m52, &[Value::F(s0f), Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m139(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/HexFormat", "of", "()Ljava/util/HexFormat;", &[])?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s2i = l0i;
s0a = rt.invoke(Call::Virtual, "java/util/HexFormat", "toHexDigits", "(JI)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::J(s1j), Value::I(s2i)])?.r();
s0a = rt.concat("#\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m140(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = Some(rt.intern("#"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m144, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1a = Some(rt.intern("#"));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l4i;
s1i = l0i;
if s0i == s1i { pc = 50; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = l0i;
s1i = l4i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m143, descriptor: "(II)Ljava/lang/String;", is_static: true }, vec![Value::I(s0i), Value::I(s1i)]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l3a.clone();
s1a = Some(rt.intern("#"));
s1i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2a = l3a.clone();
s2i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0j = match rt.invoke(Call::Static, "java/util/HexFormat", "fromHexDigitsToLong", "(Ljava/lang/CharSequence;II)J", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
l5j = s0j;
s0j = l5j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 80; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0j = l5j;
s1j = l1j;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 90; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l3a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m142, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
90 => {
s0j = l5j;
s0i = s0j as i32;
s0a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
100 => {
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m141, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 100; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 100; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m141(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Invalid color value: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m142(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("Color value out of range: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.concat("Hex color is wrong size, expected \u{1} digits but got \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Hex color must begin with #"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s1a = s0a.clone(); 
s2i = 16i32;
rt.enter(calcite_modkit::linked!("m7_library_fastutil::c5841::m4"), &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 12; continue 'run;
}
12 => {
s0i = l2i;
s1i = 16i32;
if s0i >= s1i { pc = 43; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_shr(s3i as u32);
s3i = l2i;
s4i = 3i32;
s3i = s3i & s4i;
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "getRowColumn", "(II)F", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "add", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
l2i = l2i.wrapping_add(1i32);
pc = 12; continue 'run;
}
43 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m146(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 16i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m89, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m147, descriptor: "(Ljava/util/List;)Lorg/joml/Matrix4f;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m147(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Matrix4f")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m10_library_joml::c10::m0"), &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 50; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_shr(s2i as u32);
s2i = l2i;
s3i = 3i32;
s2i = s2i & s3i;
s3a = l0a.clone();
s4i = l2i;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Float")?;
s3f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s3a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "setRowColumn", "(IIF)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::F(s3f)])?.r();
l2i = l2i.wrapping_add(1i32);
pc = 10; continue 'run;
}
50 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "determineProperties", "()Lorg/joml/Matrix4f;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m148(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s2a = Some(rt.intern("angle"));
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m150, descriptor: "(Lorg/joml/AxisAngle4f;)Ljava/lang/Float;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.get_static("net/minecraft/util/ExtraCodecs", "VECTOR3F", "Lcom/mojang/serialization/Codec;")?.r();
s3a = Some(rt.intern("axis"));
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m149, descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Vector3fc;", is_static: true }, vec![]);
s2a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "forGetter", "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", "group", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P2;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Construct { owner: "org/joml/AxisAngle4f", descriptor: "(FLorg/joml/Vector3fc;)V" }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/Products$P2", "apply", "(Lcom/mojang/datafixers/kinds/Applicative;Ljava/util/function/BiFunction;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m149(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2f = rt.get_field("org/joml/AxisAngle4f", "x", "F", &s2a)?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/AxisAngle4f", "y", "F", &s3a)?.f();
s4a = l0a.clone();
s4f = rt.get_field("org/joml/AxisAngle4f", "z", "F", &s4a)?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m150(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/AxisAngle4f", "angle", "F", &s0a)?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m151(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s2a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s2f)])?.r();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s3a.clone())])?.f();
s3a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s3f)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m152(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m89, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m153, descriptor: "(Ljava/util/List;)Lorg/joml/Quaternionf;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m153(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Quaternionf")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Float")?;
s3f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s5i = 2i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Float")?;
s4f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s6i = 3i32;
s5a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s5a.clone()), Value::I(s6i)])?.r();
s5a = rt.check_cast(s5a.take(), "java/lang/Float")?;
s5f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s5a.clone())])?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c45::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f)])?;
s0a = rt.invoke(Call::Virtual, "org/joml/Quaternionf", "normalize", "()Lorg/joml/Quaternionf;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m154(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s2a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s2f)])?.r();
s3a = l0a.clone();
s3f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s3a.clone())])?.f();
s3a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s3f)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m155(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m89, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m156, descriptor: "(Ljava/util/List;)Lorg/joml/Vector4f;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m156(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5f: f32 = 0f32;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector4f")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Float")?;
s3f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s5i = 2i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Float")?;
s4f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s4a.clone())])?.f();
s5a = l0a.clone();
s6i = 3i32;
s5a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s5a.clone()), Value::I(s6i)])?.r();
s5a = rt.check_cast(s5a.take(), "java/lang/Float")?;
s5f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s5a.clone())])?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c14::m9"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f), Value::F(s5f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m157(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "z", "()I", &[Value::R(s2a.clone())])?.i();
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m158(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m159, descriptor: "(Ljava/util/List;)Lorg/joml/Vector3i;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m159(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3i")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Integer")?;
s2i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Integer")?;
s3i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s5i = 2i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Integer")?;
s4i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s4a.clone())])?.i();
rt.enter(crate::m10_library_joml::c113::m2, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m160(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "z", "()F", &[Value::R(s2a.clone())])?.f();
s2a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s2f)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m161(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m162, descriptor: "(Ljava/util/List;)Lorg/joml/Vector3f;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m162(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector3f")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Float")?;
s3f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l0a.clone();
s5i = 2i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Float")?;
s4f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s4a.clone())])?.f();
rt.enter(calcite_modkit::linked!("m10_library_joml::c34::m2"), &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m163(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m164(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 2i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m89, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m165, descriptor: "(Ljava/util/List;)Lorg/joml/Vector2f;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m165(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/joml/Vector2f")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s4i = 1i32;
s3a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Float")?;
s3f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s3a.clone())])?.f();
rt.enter(crate::m10_library_joml::c104::m2, &[Value::R(s1a.clone()), Value::F(s2f), Value::F(s3f)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m166(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Dynamic")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c97::m1"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m167(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/Dynamic", "convert", "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/Dynamic;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/Dynamic", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m168(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "JSON", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/JavaOps", "INSTANCE", "Lcom/mojang/serialization/JavaOps;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "JAVA", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "NBT", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m164, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m163, descriptor: "(Lorg/joml/Vector2fc;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "VECTOR2F", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m161, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m160, descriptor: "(Lorg/joml/Vector3fc;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "VECTOR3F", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m158, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m157, descriptor: "(Lorg/joml/Vector3ic;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "VECTOR3I", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m155, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m154, descriptor: "(Lorg/joml/Vector4fc;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "VECTOR4F", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m152, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m151, descriptor: "(Lorg/joml/Quaternionfc;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "QUATERNIONF_COMPONENTS", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m148, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c22::m9"), &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "AXISANGLE4F", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/util/ExtraCodecs", "QUATERNIONF_COMPONENTS", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "AXISANGLE4F", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Construct { owner: "org/joml/Quaternionf", descriptor: "(Lorg/joml/AxisAngle4f;)V" }, vec![]);
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Construct { owner: "org/joml/AxisAngle4f", descriptor: "(Lorg/joml/Quaternionfc;)V" }, vec![]);
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "QUATERNIONF", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "FLOAT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m146, descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m145, descriptor: "(Lorg/joml/Matrix4fc;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "MATRIX4F", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "VECTOR3F", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m138, descriptor: "(Lorg/joml/Vector3fc;)Ljava/lang/Integer;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m12"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "RGB_COLOR_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "VECTOR4F", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m137, descriptor: "(Lorg/joml/Vector4fc;)Ljava/lang/Integer;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m12"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "ARGB_COLOR_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/util/ExtraCodecs", "VECTOR3F", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m55, descriptor: "(I)Lorg/joml/Vector3f;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m12"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "RGB_COLOR_VEC3_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/util/ExtraCodecs", "VECTOR4F", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m56, descriptor: "(I)Lorg/joml/Vector4f;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m12"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "ARGB_COLOR_VEC4_CODEC", Value::R(s0a.clone()))?;
s0i = 6i32;
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m2, &[Value::I(s0i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m43, descriptor: "(I)I", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m44, descriptor: "(I)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "RGB_COLOR_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "STRING_RGB_COLOR", Value::R(s0a.clone()))?;
s0i = 8i32;
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m2, &[Value::I(s0i)]))?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "ARGB_COLOR_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "STRING_ARGB_COLOR", Value::R(s0a.clone()))?;
s0i = 6i32;
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m2, &[Value::I(s0i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m43, descriptor: "(I)I", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m44, descriptor: "(I)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m55, descriptor: "(I)Lorg/joml/Vector3f;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m53, descriptor: "(Lorg/joml/Vector3fc;)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "RGB_COLOR_VEC3_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "STRING_RGB_VEC3_COLOR", Value::R(s0a.clone()))?;
s0i = 8i32;
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m2, &[Value::I(s0i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m56, descriptor: "(I)Lorg/joml/Vector4f;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c421::m54, descriptor: "(Lorg/joml/Vector4fc;)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "ARGB_COLOR_VEC4_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m10"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "STRING_ARGB_VEC4_COLOR", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "BYTE", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1601::m1"), descriptor: "(B)I", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m135, descriptor: "(Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "flatComapMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "UNSIGNED_BYTE", Value::R(s0a.clone()))?;
s0i = 0i32;
s1i = 2147483647i32;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m111, descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m14, &[Value::I(s0i), Value::I(s1i), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "NON_NEGATIVE_INT", Value::R(s0a.clone()))?;
s0i = 1i32;
s1i = 2147483647i32;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m110, descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m14, &[Value::I(s0i), Value::I(s1i), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "POSITIVE_INT", Value::R(s0a.clone()))?;
s0j = 0i64;
s1j = 9223372036854775807i64;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m106, descriptor: "(Ljava/lang/Long;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m16, &[Value::J(s0j), Value::J(s1j), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "NON_NEGATIVE_LONG", Value::R(s0a.clone()))?;
s0j = 1i64;
s1j = 9223372036854775807i64;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m105, descriptor: "(Ljava/lang/Long;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m16, &[Value::J(s0j), Value::J(s1j), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "POSITIVE_LONG", Value::R(s0a.clone()))?;
s0f = f32::from_bits(0x0);
s1f = f32::from_bits(0x7f7fffff);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m99, descriptor: "(Ljava/lang/Float;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m18, &[Value::F(s0f), Value::F(s1f), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "NON_NEGATIVE_FLOAT", Value::R(s0a.clone()))?;
s0f = f32::from_bits(0x0);
s1f = f32::from_bits(0x7f7fffff);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m98, descriptor: "(Ljava/lang/Float;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m19, &[Value::F(s0f), Value::F(s1f), Value::R(s2a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "POSITIVE_FLOAT", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m87, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/util/regex/Pattern", name: "pattern", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "PATTERN", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/time/format/DateTimeFormatter", "ISO_INSTANT", "Ljava/time/format/DateTimeFormatter;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m27, &[Value::R(s0a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/time/Instant", name: "from", descriptor: "(Ljava/time/temporal/TemporalAccessor;)Ljava/time/Instant;" }, vec![]);
s2a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "INSTANT_ISO8601", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m84, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m83, descriptor: "([B)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "BASE64_STRING", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m82, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m9_library_commons_lang3::c64::m4"), descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "ESCAPED_STRING", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m79, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/util/ExtraCodecs$TagOrElementLocation", name: "decoratedId", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "TAG_OR_ELEMENT_ID", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m78, descriptor: "(Ljava/util/Optional;)Ljava/util/OptionalLong;", is_static: true }, vec![]);
rt.put_static("net/minecraft/util/ExtraCodecs", "toOptionalLong", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m77, descriptor: "(Ljava/util/OptionalLong;)Ljava/util/Optional;", is_static: true }, vec![]);
rt.put_static("net/minecraft/util/ExtraCodecs", "fromOptionalLong", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "LONG_STREAM", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m76, descriptor: "(Ljava/util/stream/LongStream;)Ljava/util/BitSet;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m75, descriptor: "(Ljava/util/BitSet;)Ljava/util/stream/LongStream;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "BIT_SET", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m72, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c22::m9"), &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "PROPERTY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m20"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m70, descriptor: "(Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/UnboundedMapCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("net/minecraft/util/ExtraCodecs", "PROPERTY", "Lcom/mojang/serialization/Codec;")?.r();
s2i = 16i32;
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "sizeLimitedListOf", "(I)Lcom/mojang/serialization/Codec;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m8"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m66, descriptor: "(Lcom/mojang/datafixers/util/Either;)Lcom/mojang/authlib/properties/PropertyMap;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m65, descriptor: "(Lcom/mojang/authlib/properties/PropertyMap;)Lcom/mojang/datafixers/util/Either;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "PROPERTY_MAP", Value::R(s0a.clone()))?;
s0i = 0i32;
s1i = 16i32;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c58::m63"), &[Value::I(s0i), Value::I(s1i)]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m63, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "PLAYER_NAME", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "AUTHLIB_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m29, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "codec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "AUTHLIB_GAME_PROFILE", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s0a = rt.init("net/minecraft/util/ExtraCodecs").and_then(|()| rt.enter(crate::m11_library_server::c491::m29, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "STORED_GAME_PROFILE", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m60, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "NON_EMPTY_STRING", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m58, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Character", name: "toString", descriptor: "(I)Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "CODEPOINT", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m54, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "RESOURCE_PATH_CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m53, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/net/URI", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "UNTRUSTED_URI", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c491::m51, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/ExtraCodecs", "CHAT_STRING", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/ExtraCodecs",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "converter", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Lcom/mojang/serialization/Codec<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hexColor", descriptor: "(I)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(I)Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intervalCodec", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/lang/String;Ljava/lang/String;Ljava/util/function/BiFunction;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<P:Ljava/lang/Object;I:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TP;>;Ljava/lang/String;Ljava/lang/String;Ljava/util/function/BiFunction<TP;TP;Lcom/mojang/serialization/DataResult<TI;>;>;Ljava/util/function/Function<TI;TP;>;Ljava/util/function/Function<TI;TP;>;)Lcom/mojang/serialization/Codec<TI;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElsePartial", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Codec$ResultFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/serialization/Codec$ResultFunction<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "idResolverCodec", descriptor: "(Ljava/util/function/ToIntFunction;Ljava/util/function/IntFunction;I)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/ToIntFunction<TE;>;Ljava/util/function/IntFunction<TE;>;I)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "idResolverCodec", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<I:Ljava/lang/Object;E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TI;>;Ljava/util/function/Function<TI;TE;>;Ljava/util/function/Function<TE;TI;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orCompressed", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;Lcom/mojang/serialization/Codec<TE;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orCompressed", descriptor: "(Lcom/mojang/serialization/MapCodec;Lcom/mojang/serialization/MapCodec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/MapCodec<TE;>;Lcom/mojang/serialization/MapCodec<TE;>;)Lcom/mojang/serialization/MapCodec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "overrideLifecycle", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;Ljava/util/function/Function<TE;Lcom/mojang/serialization/Lifecycle;>;Ljava/util/function/Function<TE;Lcom/mojang/serialization/Lifecycle;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "overrideLifecycle", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;Ljava/util/function/Function<TE;Lcom/mojang/serialization/Lifecycle;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "strictUnboundedMap", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lnet/minecraft/util/ExtraCodecs$StrictUnboundedMapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TK;>;Lcom/mojang/serialization/Codec<TV;>;)Lnet/minecraft/util/ExtraCodecs$StrictUnboundedMapCodec<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compactListCodec", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;)Lcom/mojang/serialization/Codec<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compactListCodec", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;Lcom/mojang/serialization/Codec<Ljava/util/List<TE;>;>;)Lcom/mojang/serialization/Codec<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intRangeWithMessage", descriptor: "(IILjava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(IILjava/util/function/Function<Ljava/lang/Integer;Ljava/lang/String;>;)Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intRange", descriptor: "(II)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "longRangeWithMessage", descriptor: "(JJLjava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(JJLjava/util/function/Function<Ljava/lang/Long;Ljava/lang/String;>;)Lcom/mojang/serialization/Codec<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "longRange", descriptor: "(II)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/mojang/serialization/Codec<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floatRangeMinInclusiveWithMessage", descriptor: "(FFLjava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(FFLjava/util/function/Function<Ljava/lang/Float;Ljava/lang/String;>;)Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floatRangeMinExclusiveWithMessage", descriptor: "(FFLjava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(FFLjava/util/function/Function<Ljava/lang/Float;Ljava/lang/String;>;)Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floatRange", descriptor: "(FF)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(FF)Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nonEmptyList", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<Ljava/util/List<TT;>;>;)Lcom/mojang/serialization/Codec<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nonEmptyHolderSet", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<Lnet/minecraft/core/HolderSet<TT;>;>;)Lcom/mojang/serialization/Codec<Lnet/minecraft/core/HolderSet<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nonEmptyMap", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<M::Ljava/util/Map<**>;>(Lcom/mojang/serialization/Codec<TM;>;)Lcom/mojang/serialization/Codec<TM;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "retrieveContext", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/DynamicOps<*>;Lcom/mojang/serialization/DataResult<TE;>;>;)Lcom/mojang/serialization/MapCodec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureHomogenous", descriptor: "(Ljava/util/function/Function;)Ljava/util/function/Function;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;L::Ljava/util/Collection<TE;>;T:Ljava/lang/Object;>(Ljava/util/function/Function<TE;TT;>;)Ljava/util/function/Function<TL;Lcom/mojang/serialization/DataResult<TL;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "catchDecoderException", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "temporalCodec", descriptor: "(Ljava/time/format/DateTimeFormatter;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/time/format/DateTimeFormatter;)Lcom/mojang/serialization/Codec<Ljava/time/temporal/TemporalAccessor;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asOptionalLong", descriptor: "(Lcom/mojang/serialization/MapCodec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/mojang/serialization/MapCodec<Ljava/util/Optional<Ljava/lang/Long;>;>;)Lcom/mojang/serialization/MapCodec<Ljava/util/OptionalLong;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "gameProfileCodec", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/mojang/serialization/Codec<Ljava/util/UUID;>;)Lcom/mojang/serialization/MapCodec<Lcom/mojang/authlib/GameProfile;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sizeLimitedMap", descriptor: "(Lcom/mojang/serialization/Codec;I)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<Ljava/util/Map<TK;TV;>;>;I)Lcom/mojang/serialization/Codec<Ljava/util/Map<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "object2BooleanMap", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TT;>;)Lcom/mojang/serialization/Codec<Lit/unimi/dsi/fastutil/objects/Object2BooleanMap<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchOptionalValue", descriptor: "(Ljava/lang/String;Ljava/lang/String;Lcom/mojang/serialization/Codec;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/String;Ljava/lang/String;Lcom/mojang/serialization/Codec<TK;>;Ljava/util/function/Function<-TV;+TK;>;Ljava/util/function/Function<-TK;+Lcom/mojang/serialization/Codec<+TV;>;>;)Lcom/mojang/serialization/MapCodec<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "optionalEmptyMap", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TA;>;)Lcom/mojang/serialization/Codec<Ljava/util/Optional<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "legacyEnum", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/util/function/Function<Ljava/lang/String;TE;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "pathCodec", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/function/Function<Ljava/lang/String;Ljava/nio/file/Path;>;)Lcom/mojang/serialization/Codec<Ljava/nio/file/Path;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "relativeNormalizedSubPathCodec", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/function/Function<Ljava/lang/String;Ljava/nio/file/Path;>;)Lcom/mojang/serialization/Codec<Ljava/nio/file/Path;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "guardedPathCodec", descriptor: "(Ljava/nio/file/Path;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/nio/file/Path;)Lcom/mojang/serialization/Codec<Ljava/nio/file/Path;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalAlwaysPresentFieldOf", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/lang/String;Ljava/lang/Object;Z)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TA;>;Ljava/lang/String;TA;Z)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalAlwaysPresentFieldOf", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TA;>;Ljava/lang/String;TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalAlwaysPresentFieldOf$0", descriptor: "(Ljava/lang/Object;Ljava/util/Optional;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$guardedPathCodec$1", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$guardedPathCodec$2", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$guardedPathCodec$0", descriptor: "(Ljava/nio/file/FileSystem;Ljava/lang/String;)Ljava/nio/file/Path;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$relativeNormalizedSubPathCodec$0", descriptor: "(Ljava/nio/file/Path;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$relativeNormalizedSubPathCodec$3", descriptor: "(Ljava/nio/file/Path;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$relativeNormalizedSubPathCodec$2", descriptor: "(Ljava/nio/file/Path;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$relativeNormalizedSubPathCodec$1", descriptor: "(Ljava/nio/file/Path;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$pathCodec$0", descriptor: "(Ljava/nio/file/Path;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$legacyEnum$0", descriptor: "(Ljava/util/function/Function;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$legacyEnum$1", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$63", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$64", descriptor: "(C)Ljava/lang/String;", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$62", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$60", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$61", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sizeLimitedMap$0", descriptor: "(ILjava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sizeLimitedMap$1", descriptor: "(Ljava/util/Map;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$58", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$59", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$56", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$57", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$gameProfileCodec$0", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$54", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$55", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$53", descriptor: "(Lcom/mojang/authlib/properties/PropertyMap;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$49", descriptor: "(Lcom/mojang/datafixers/util/Either;)Lcom/mojang/authlib/properties/PropertyMap;", is_static: true, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$52", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/util/List;)V", is_static: true, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$50", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/util/Map;)V", is_static: true, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$51", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;Ljava/lang/String;Ljava/util/List;)V", is_static: true, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$47", descriptor: "(Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$48", descriptor: "(Ljava/util/Map;)Ljava/lang/String;", is_static: true, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$44", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$46", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Optional;)Lcom/mojang/authlib/properties/Property;", is_static: true, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$45", descriptor: "(Lcom/mojang/authlib/properties/Property;)Ljava/util/Optional;", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$43", descriptor: "(Ljava/util/BitSet;)Ljava/util/stream/LongStream;", is_static: true, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$42", descriptor: "(Ljava/util/stream/LongStream;)Ljava/util/BitSet;", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$41", descriptor: "(Ljava/util/OptionalLong;)Ljava/util/Optional;", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$40", descriptor: "(Ljava/util/Optional;)Ljava/util/OptionalLong;", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$37", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$39", descriptor: "(Lnet/minecraft/resources/Identifier;)Lnet/minecraft/util/ExtraCodecs$TagOrElementLocation;", is_static: true, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$38", descriptor: "(Lnet/minecraft/resources/Identifier;)Lnet/minecraft/util/ExtraCodecs$TagOrElementLocation;", is_static: true, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$36", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$35", descriptor: "([B)Ljava/lang/String;", is_static: true, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$33", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$34", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$temporalCodec$0", descriptor: "(Ljava/time/format/DateTimeFormatter;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$31", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$32", descriptor: "(Ljava/lang/String;Ljava/util/regex/PatternSyntaxException;)Ljava/lang/String;", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ensureHomogenous$0", descriptor: "(Ljava/util/function/Function;Ljava/util/Collection;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ensureHomogenous$1", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyMap$0", descriptor: "(Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyMap$1", descriptor: "()Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyHolderSet$0", descriptor: "(Lnet/minecraft/core/HolderSet;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyHolderSet$1", descriptor: "()Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyList$0", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nonEmptyList$1", descriptor: "()Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$floatRange$0", descriptor: "(FFLjava/lang/Float;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$30", descriptor: "(Ljava/lang/Float;)Ljava/lang/String;", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$29", descriptor: "(Ljava/lang/Float;)Ljava/lang/String;", is_static: true, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$floatRangeMinExclusiveWithMessage$0", descriptor: "(FFLjava/util/function/Function;Ljava/lang/Float;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$floatRangeMinExclusiveWithMessage$1", descriptor: "(Ljava/util/function/Function;Ljava/lang/Float;)Ljava/lang/String;", is_static: true, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$floatRangeMinInclusiveWithMessage$0", descriptor: "(FFLjava/util/function/Function;Ljava/lang/Float;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m102 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$floatRangeMinInclusiveWithMessage$1", descriptor: "(Ljava/util/function/Function;Ljava/lang/Float;)Ljava/lang/String;", is_static: true, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$longRange$0", descriptor: "(IILjava/lang/Long;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$28", descriptor: "(Ljava/lang/Long;)Ljava/lang/String;", is_static: true, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$27", descriptor: "(Ljava/lang/Long;)Ljava/lang/String;", is_static: true, code: Some(m106 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$longRangeWithMessage$0", descriptor: "(JJLjava/util/function/Function;Ljava/lang/Long;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m107 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$longRangeWithMessage$1", descriptor: "(Ljava/util/function/Function;Ljava/lang/Long;)Ljava/lang/String;", is_static: true, code: Some(m108 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intRange$0", descriptor: "(IILjava/lang/Integer;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$26", descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$25", descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intRangeWithMessage$0", descriptor: "(IILjava/util/function/Function;Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intRangeWithMessage$1", descriptor: "(Ljava/util/function/Function;Ljava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compactListCodec$2", descriptor: "(Ljava/util/List;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compactListCodec$0", descriptor: "(Lcom/mojang/datafixers/util/Either;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compactListCodec$1", descriptor: "(Ljava/util/List;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$7", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$8", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$5", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$6", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$3", descriptor: "(Ljava/util/function/ToIntFunction;ILjava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$4", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: Some(m122 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$0", descriptor: "(Ljava/util/function/IntFunction;Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m123 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$1", descriptor: "(Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$idResolverCodec$2", descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$8", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$6", descriptor: "(Ljava/util/function/BiFunction;Lcom/mojang/datafixers/util/Either;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$7", descriptor: "(Ljava/util/function/BiFunction;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$5", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$4", descriptor: "(Ljava/util/function/BiFunction;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$3", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/lang/String;Ljava/lang/String;Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$2", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$0", descriptor: "(Ljava/util/function/BiFunction;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$intervalCodec$1", descriptor: "(Ljava/util/function/BiFunction;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$23", descriptor: "(Ljava/lang/Integer;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m135 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$24", descriptor: "(Ljava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m136 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$22", descriptor: "(Lorg/joml/Vector4fc;)Ljava/lang/Integer;", is_static: true, code: Some(m137 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$21", descriptor: "(Lorg/joml/Vector3fc;)Ljava/lang/Integer;", is_static: true, code: Some(m138 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$5", descriptor: "(ILjava/lang/Integer;)Ljava/lang/String;", is_static: true, code: Some(m139 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$0", descriptor: "(IJLjava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m140 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$4", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m141 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$3", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m142 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$2", descriptor: "(II)Ljava/lang/String;", is_static: true, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hexColor$1", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$20", descriptor: "(Lorg/joml/Matrix4fc;)Ljava/util/List;", is_static: true, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$18", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m146 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$19", descriptor: "(Ljava/util/List;)Lorg/joml/Matrix4f;", is_static: true, code: Some(m147 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$15", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;)Lcom/mojang/datafixers/kinds/App;", is_static: true, code: Some(m148 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$17", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Vector3fc;", is_static: true, code: Some(m149 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$16", descriptor: "(Lorg/joml/AxisAngle4f;)Ljava/lang/Float;", is_static: true, code: Some(m150 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$14", descriptor: "(Lorg/joml/Quaternionfc;)Ljava/util/List;", is_static: true, code: Some(m151 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$12", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m152 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$13", descriptor: "(Ljava/util/List;)Lorg/joml/Quaternionf;", is_static: true, code: Some(m153 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$11", descriptor: "(Lorg/joml/Vector4fc;)Ljava/util/List;", is_static: true, code: Some(m154 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$9", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m155 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$10", descriptor: "(Ljava/util/List;)Lorg/joml/Vector4f;", is_static: true, code: Some(m156 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$8", descriptor: "(Lorg/joml/Vector3ic;)Ljava/util/List;", is_static: true, code: Some(m157 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$6", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m158 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$7", descriptor: "(Ljava/util/List;)Lorg/joml/Vector3i;", is_static: true, code: Some(m159 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$5", descriptor: "(Lorg/joml/Vector3fc;)Ljava/util/List;", is_static: true, code: Some(m160 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m161 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Ljava/util/List;)Lorg/joml/Vector3f;", is_static: true, code: Some(m162 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Lorg/joml/Vector2fc;)Ljava/util/List;", is_static: true, code: Some(m163 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m164 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/util/List;)Lorg/joml/Vector2f;", is_static: true, code: Some(m165 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$converter$1", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/Dynamic;", is_static: true, code: Some(m166 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$converter$0", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/Dynamic;)Ljava/lang/Object;", is_static: true, code: Some(m167 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m168 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "JSON", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lcom/google/gson/JsonElement;>;"), annotations: &[] } }, FieldInfo { name: "JAVA", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "NBT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] } }, FieldInfo { name: "VECTOR2F", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector2fc;>;"), annotations: &[] } }, FieldInfo { name: "VECTOR3F", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector3fc;>;"), annotations: &[] } }, FieldInfo { name: "VECTOR3I", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector3ic;>;"), annotations: &[] } }, FieldInfo { name: "VECTOR4F", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector4fc;>;"), annotations: &[] } }, FieldInfo { name: "QUATERNIONF_COMPONENTS", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Quaternionfc;>;"), annotations: &[] } }, FieldInfo { name: "AXISANGLE4F", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/AxisAngle4f;>;"), annotations: &[] } }, FieldInfo { name: "QUATERNIONF", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Quaternionfc;>;"), annotations: &[] } }, FieldInfo { name: "MATRIX4F", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Matrix4fc;>;"), annotations: &[] } }, FieldInfo { name: "HEX_COLOR_PREFIX", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("#")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RGB_COLOR_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "ARGB_COLOR_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "RGB_COLOR_VEC3_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector3fc;>;"), annotations: &[] } }, FieldInfo { name: "ARGB_COLOR_VEC4_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector4fc;>;"), annotations: &[] } }, FieldInfo { name: "STRING_RGB_COLOR", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "STRING_ARGB_COLOR", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "STRING_RGB_VEC3_COLOR", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector3fc;>;"), annotations: &[] } }, FieldInfo { name: "STRING_ARGB_VEC4_COLOR", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lorg/joml/Vector4fc;>;"), annotations: &[] } }, FieldInfo { name: "UNSIGNED_BYTE", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "NON_NEGATIVE_INT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "POSITIVE_INT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "NON_NEGATIVE_LONG", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Long;>;"), annotations: &[] } }, FieldInfo { name: "POSITIVE_LONG", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Long;>;"), annotations: &[] } }, FieldInfo { name: "NON_NEGATIVE_FLOAT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] } }, FieldInfo { name: "POSITIVE_FLOAT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] } }, FieldInfo { name: "PATTERN", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/regex/Pattern;>;"), annotations: &[] } }, FieldInfo { name: "INSTANT_ISO8601", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/time/Instant;>;"), annotations: &[] } }, FieldInfo { name: "BASE64_STRING", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<[B>;"), annotations: &[] } }, FieldInfo { name: "ESCAPED_STRING", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "TAG_OR_ELEMENT_ID", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/util/ExtraCodecs$TagOrElementLocation;>;"), annotations: &[] } }, FieldInfo { name: "toOptionalLong", descriptor: "Ljava/util/function/Function;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Ljava/util/function/Function<Ljava/util/Optional<Ljava/lang/Long;>;Ljava/util/OptionalLong;>;"), annotations: &[] } }, FieldInfo { name: "fromOptionalLong", descriptor: "Ljava/util/function/Function;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Ljava/util/function/Function<Ljava/util/OptionalLong;Ljava/util/Optional<Ljava/lang/Long;>;>;"), annotations: &[] } }, FieldInfo { name: "BIT_SET", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/util/BitSet;>;"), annotations: &[] } }, FieldInfo { name: "MAX_PROPERTY_NAME_LENGTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_PROPERTY_VALUE_LENGTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(32767)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_PROPERTY_SIGNATURE_LENGTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_PROPERTIES", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PROPERTY", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/mojang/serialization/Codec<Lcom/mojang/authlib/properties/Property;>;"), annotations: &[] } }, FieldInfo { name: "PROPERTY_MAP", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lcom/mojang/authlib/properties/PropertyMap;>;"), annotations: &[] } }, FieldInfo { name: "PLAYER_NAME", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "AUTHLIB_GAME_PROFILE", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lcom/mojang/authlib/GameProfile;>;"), annotations: &[] } }, FieldInfo { name: "STORED_GAME_PROFILE", descriptor: "Lcom/mojang/serialization/MapCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/MapCodec<Lcom/mojang/authlib/GameProfile;>;"), annotations: &[] } }, FieldInfo { name: "NON_EMPTY_STRING", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "CODEPOINT", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "RESOURCE_PATH_CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "UNTRUSTED_URI", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/net/URI;>;"), annotations: &[] } }, FieldInfo { name: "CHAT_STRING", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
