#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/Codec$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c133::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m3, &[Value::I(s1i)]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.concat("Codec[\u{1} \u{1}]", &[], &[(b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone()))])?;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Codec$2")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s4a = l2a.clone();
rt.enter(crate::m5_library_datafixerupper::c71::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Codec$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m5_library_datafixerupper::c104::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/codecs/EitherCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c11::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withAlternative", "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c165::m15, descriptor: "(Lcom/mojang/datafixers/util/Either;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c165::m10, descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withAlternative", "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m88, descriptor: "(Ljava/util/function/Function;Lcom/mojang/datafixers/util/Either;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c165::m10, descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = 2147483647i32;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/ListCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m5_library_datafixerupper::c34::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/codecs/UnboundedMapCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m85, descriptor: "(Ljava/util/function/Function;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m82, descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "flatXmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/OptionalFieldCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4i = l2i;
rt.enter(crate::m5_library_datafixerupper::c18::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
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
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m16, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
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
s1i = l1i;
s2i = l2i;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l1i;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "listOf", "(II)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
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
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("\u{1}[xmapped]", &[], &[(b'L', Value::R(s2a.clone()))])?;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "comap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("\u{1}[comapFlatMapped]", &[], &[(b'L', Value::R(s2a.clone()))])?;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "flatComap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("\u{1}[flatComapMapped]", &[], &[(b'L', Value::R(s2a.clone()))])?;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "flatComap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.concat("\u{1}[flatXmapped]", &[], &[(b'L', Value::R(s2a.clone()))])?;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m5_library_datafixerupper::c61::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.enter(crate::m5_library_datafixerupper::c86::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/Codec", name: "lambda$fieldOf$10", descriptor: "(Ljava/lang/String;)Ljava/lang/String;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s0a = rt.init("com/mojang/serialization/MapCodec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c128::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = 0i32;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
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
s3i = 0i32;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Ljava/lang/Object;Z)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m1, &[]))?.r();
s3a = l2a.clone();
s4a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s5i = 0i32;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Z)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = 1i32;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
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
s3i = 1i32;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Ljava/lang/Object;Z)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m1, &[]))?.r();
s3a = l2a.clone();
s4a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "lenientOptionalFieldOf", "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s5i = 1i32;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "optionalFieldOf", "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Z)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l3i;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m79, descriptor: "(Ljava/lang/Object;Ljava/util/Optional;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m78, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Optional;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "xmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l5i;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "stable", "()Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = l4a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m76, descriptor: "(Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Ljava/util/Optional;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]);
s2a = l3a.clone();
s3a = l4a.clone();
s4a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m75, descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "flatXmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Codec$4")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c111::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/mojang/datafixers/DataFixUtils").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c482::m14"), &[Value::R(s1a.clone())]))?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "orElse", "(Ljava/util/function/UnaryOperator;Ljava/lang/Object;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s1a = rt.new_object("com/mojang/serialization/Codec$5")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
s5a = l2a.clone();
rt.enter(crate::m5_library_datafixerupper::c6::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "mapResult", "(Lcom/mojang/serialization/Codec$ResultFunction;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/mojang/datafixers/DataFixUtils").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c482::m14"), &[Value::R(s1a.clone())]))?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "orElseGet", "(Ljava/util/function/UnaryOperator;Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s1a = rt.new_object("com/mojang/serialization/Codec$6")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
s5a = l2a.clone();
rt.enter(crate::m5_library_datafixerupper::c134::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "mapResult", "(Lcom/mojang/serialization/Codec$ResultFunction;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/mojang/serialization/Codec$7")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c81::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "mapResult", "(Lcom/mojang/serialization/Codec$ResultFunction;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/mojang/serialization/Codec$8")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c119::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "mapResult", "(Lcom/mojang/serialization/Codec$ResultFunction;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.enter(crate::m5_library_datafixerupper::c86::m10, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = Some(rt.intern("type"));
s2a = l1a.clone();
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "dispatch", "(Ljava/lang/String;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "dispatch", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "dispatchStable", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "partialDispatch", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("type"));
s2a = l1a.clone();
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "dispatchMap", "(Ljava/lang/String;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "dispatchMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "flatXmap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1i = l0i;
s2i = l1i;
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m70, descriptor: "(IILjava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::I(s1i), Value::I(s2i)]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "validate", "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s1i = l0i;
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c58::m63, &[Value::I(s0i), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "withLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "promotePartial", "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "fieldOf", "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 23; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l0i;
s3i = l1i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m72, descriptor: "(Ljava/lang/String;III)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0i = l3i;
s1i = l1i;
if s0i <= s1i { pc = 41; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l0i;
s3i = l1i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m71, descriptor: "(Ljava/lang/String;III)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
41 => {
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3i = l3i;
s0a = rt.concat("String \"\u{1}\" is too long: \u{1}, expected range [\u{1}-\u{1}]", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3i = l3i;
s0a = rt.concat("String \"\u{1}\" is too short: \u{1}, expected range [\u{1}-\u{1}]", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
pc = 26; continue 'run;
}
18 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m77, descriptor: "(Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
pc = 18; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
pc = 18; continue 'run;
}
18 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Field[\u{1}: \u{1}]", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m83, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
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
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m84, descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.concat("Element with unknown name: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m86, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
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
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m87, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.concat("Unknown element name:\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c58::m89, descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Either", "map", "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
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

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Codec$9")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c47::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "BOOL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$10")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c2::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "BYTE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$11")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c135::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "SHORT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$12")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c99::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "INT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$13")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c125::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "LONG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$14")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c114::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "FLOAT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$15")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c65::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$16")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c102::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$17")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c46::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "BYTE_BUFFER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$18")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c101::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "INT_STREAM", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$19")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c79::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "LONG_STREAM", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Codec$20")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c7::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Codec", "PASSTHROUGH", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/mojang/datafixers/util/Unit", "INSTANCE", "Lcom/mojang/datafixers/util/Unit;")?.r();
s0a = rt.init("com/mojang/serialization/MapCodec").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c128::m28, &[Value::R(s0a.clone())]))?.r();
rt.put_static("com/mojang/serialization/Codec", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Codec",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/Encoder", "com/mojang/serialization/Decoder"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stable", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "deprecated", descriptor: "(I)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/Encoder;Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Encoder<TA;>;Lcom/mojang/serialization/Decoder<TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/Encoder;Lcom/mojang/serialization/Decoder;Ljava/lang/String;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Encoder<TA;>;Lcom/mojang/serialization/Decoder<TA;>;Ljava/lang/String;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/MapEncoder<TA;>;Lcom/mojang/serialization/MapDecoder<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/MapEncoder<TA;>;Lcom/mojang/serialization/MapDecoder<TA;>;Ljava/util/function/Supplier<Ljava/lang/String;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pair", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TF;>;Lcom/mojang/serialization/Codec<TS;>;)Lcom/mojang/serialization/Codec<Lcom/mojang/datafixers/util/Pair<TF;TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "either", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TF;>;Lcom/mojang/serialization/Codec<TS;>;)Lcom/mojang/serialization/Codec<Lcom/mojang/datafixers/util/Either<TF;TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "xor", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TF;>;Lcom/mojang/serialization/Codec<TS;>;)Lcom/mojang/serialization/Codec<Lcom/mojang/datafixers/util/Either<TF;TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withAlternative", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TT;>;Lcom/mojang/serialization/Codec<+TT;>;)Lcom/mojang/serialization/Codec<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withAlternative", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Codec<+TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withAlternative", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;U:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TT;>;Lcom/mojang/serialization/Codec<TU;>;Ljava/util/function/Function<TU;TT;>;)Lcom/mojang/serialization/Codec<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withAlternative", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TU;>;Ljava/util/function/Function<TU;TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapPair", descriptor: "(Lcom/mojang/serialization/MapCodec;Lcom/mojang/serialization/MapCodec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/serialization/MapCodec<TF;>;Lcom/mojang/serialization/MapCodec<TS;>;)Lcom/mojang/serialization/MapCodec<Lcom/mojang/datafixers/util/Pair<TF;TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapEither", descriptor: "(Lcom/mojang/serialization/MapCodec;Lcom/mojang/serialization/MapCodec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/serialization/MapCodec<TF;>;Lcom/mojang/serialization/MapCodec<TS;>;)Lcom/mojang/serialization/MapCodec<Lcom/mojang/datafixers/util/Either<TF;TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "list", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;)Lcom/mojang/serialization/Codec<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "list", descriptor: "(Lcom/mojang/serialization/Codec;II)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TE;>;II)Lcom/mojang/serialization/Codec<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compoundList", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TK;>;Lcom/mojang/serialization/Codec<TV;>;)Lcom/mojang/serialization/Codec<Ljava/util/List<Lcom/mojang/datafixers/util/Pair<TK;TV;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "simpleMap", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Keyable;)Lcom/mojang/serialization/codecs/SimpleMapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TK;>;Lcom/mojang/serialization/Codec<TV;>;Lcom/mojang/serialization/Keyable;)Lcom/mojang/serialization/codecs/SimpleMapCodec<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unboundedMap", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/codecs/UnboundedMapCodec;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TK;>;Lcom/mojang/serialization/Codec<TV;>;)Lcom/mojang/serialization/codecs/UnboundedMapCodec<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchedMap", descriptor: "(Lcom/mojang/serialization/Codec;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TK;>;Ljava/util/function/Function<TK;Lcom/mojang/serialization/Codec<+TV;>;>;)Lcom/mojang/serialization/Codec<Ljava/util/Map<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stringResolver", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<TE;Ljava/lang/String;>;Ljava/util/function/Function<Ljava/lang/String;TE;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalField", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Codec;Z)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;>(Ljava/lang/String;Lcom/mojang/serialization/Codec<TF;>;Z)Lcom/mojang/serialization/MapCodec<Ljava/util/Optional<TF;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "recursive", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/lang/String;Ljava/util/function/Function<Lcom/mojang/serialization/Codec<TA;>;Lcom/mojang/serialization/Codec<TA;>;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lazyInitialized", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/util/function/Supplier<Lcom/mojang/serialization/Codec<TA;>;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listOf", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<Ljava/util/List<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listOf", descriptor: "(II)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(II)Lcom/mojang/serialization/Codec<Ljava/util/List<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sizeLimitedListOf", descriptor: "(I)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/mojang/serialization/Codec<Ljava/util/List<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "xmap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+TS;>;Ljava/util/function/Function<-TS;+TA;>;)Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comapFlatMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+TS;>;>;Ljava/util/function/Function<-TS;+TA;>;)Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatComapMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+TS;>;Ljava/util/function/Function<-TS;+Lcom/mojang/serialization/DataResult<+TA;>;>;)Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatXmap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+TS;>;>;Ljava/util/function/Function<-TS;+Lcom/mojang/serialization/DataResult<+TA;>;>;)Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec<Ljava/util/Optional<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TA;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;TA;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lenientOptionalFieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec<Ljava/util/Optional<TA;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lenientOptionalFieldOf", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lenientOptionalFieldOf", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TA;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lenientOptionalFieldOf", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;TA;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Z)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/String;TA;Z)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "optionalFieldOf", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Z)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/Lifecycle;TA;Lcom/mojang/serialization/Lifecycle;Z)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapResult", descriptor: "(Lcom/mojang/serialization/Codec$ResultFunction;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Codec$ResultFunction<TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;TA;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/util/function/UnaryOperator;Ljava/lang/Object;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;TA;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/Consumer;Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/UnaryOperator;Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TA;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "promotePartial", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatch", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatch", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/String;Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchStable", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "partialDispatch", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/String;Ljava/util/function/Function<-TE;+Lcom/mojang/serialization/DataResult<+TA;>;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+Lcom/mojang/serialization/MapCodec<+TE;>;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/MapCodec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchMap", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/String;Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/MapCodec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "validate", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Function<TA;Lcom/mojang/serialization/DataResult<TA;>;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "checkRange", descriptor: "(Ljava/lang/Number;Ljava/lang/Number;)Ljava/util/function/Function;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<N:Ljava/lang/Number;:Ljava/lang/Comparable<TN;>;>(TN;TN;)Ljava/util/function/Function<TN;Lcom/mojang/serialization/DataResult<TN;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intRange", descriptor: "(II)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/mojang/serialization/Codec<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floatRange", descriptor: "(FF)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(FF)Lcom/mojang/serialization/Codec<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "doubleRange", descriptor: "(DD)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(DD)Lcom/mojang/serialization/Codec<Ljava/lang/Double;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "string", descriptor: "(II)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sizeLimitedString", descriptor: "(I)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(I)Lcom/mojang/serialization/Codec<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Encoder;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "promotePartial", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$string$20", descriptor: "(IILjava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$string$19", descriptor: "(Ljava/lang/String;III)Ljava/lang/String;", is_static: true, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$string$18", descriptor: "(Ljava/lang/String;III)Ljava/lang/String;", is_static: true, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$checkRange$17", descriptor: "(Ljava/lang/Number;Ljava/lang/Number;Ljava/lang/Number;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$checkRange$16", descriptor: "(Ljava/lang/Number;Ljava/lang/Number;Ljava/lang/Number;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalFieldOf$15", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalFieldOf$14", descriptor: "(Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;Ljava/util/Optional;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalFieldOf$13", descriptor: "(Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalFieldOf$12", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Optional;", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$optionalFieldOf$11", descriptor: "(Ljava/lang/Object;Ljava/util/Optional;)Ljava/lang/Object;", is_static: true, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fieldOf$10", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lazyInitialized$9", descriptor: "(Ljava/util/function/Supplier;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$8", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$7", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$6", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$5", descriptor: "(Ljava/util/function/Function;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$4", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$stringResolver$3", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withAlternative$2", descriptor: "(Ljava/util/function/Function;Lcom/mojang/datafixers/util/Either;)Ljava/lang/Object;", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withAlternative$1", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$of$0", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BOOL", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Boolean;>;"), annotations: &[] } }, FieldInfo { name: "BYTE", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Byte;>;"), annotations: &[] } }, FieldInfo { name: "SHORT", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Short;>;"), annotations: &[] } }, FieldInfo { name: "INT", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "LONG", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Long;>;"), annotations: &[] } }, FieldInfo { name: "FLOAT", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Float;>;"), annotations: &[] } }, FieldInfo { name: "DOUBLE", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/Double;>;"), annotations: &[] } }, FieldInfo { name: "STRING", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "BYTE_BUFFER", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/nio/ByteBuffer;>;"), annotations: &[] } }, FieldInfo { name: "INT_STREAM", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/util/stream/IntStream;>;"), annotations: &[] } }, FieldInfo { name: "LONG_STREAM", descriptor: "Lcom/mojang/serialization/codecs/PrimitiveCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/codecs/PrimitiveCodec<Ljava/util/stream/LongStream;>;"), annotations: &[] } }, FieldInfo { name: "PASSTHROUGH", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lcom/mojang/serialization/Dynamic<*>;>;"), annotations: &[] } }, FieldInfo { name: "EMPTY", descriptor: "Lcom/mojang/serialization/MapCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/MapCodec<Lcom/mojang/datafixers/util/Unit;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<A:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/serialization/Encoder<TA;>;Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] },
    record: &[],
};
