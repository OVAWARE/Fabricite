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
rt.enter(crate::m9_library_datafixerupper::c90::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s0a = rt.new_object("com/mojang/serialization/MapCodec$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c74::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapCodec$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c91::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapCodec$MapCodecCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c138::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "withLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "comap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapEncoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapDecoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/MapCodec", name: "lambda$xmap$1", descriptor: "()Ljava/lang/String;" }, vec![Value::R(s2a.clone())]);
s0a = rt.init("com/mojang/serialization/MapCodec").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c128::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "flatComap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapEncoder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapDecoder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/MapCodec", name: "lambda$flatXmap$2", descriptor: "()Ljava/lang/String;" }, vec![Value::R(s2a.clone())]);
s0a = rt.init("com/mojang/serialization/Codec").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c58::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "partialDispatch", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c128::m37, descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c128::m36, descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "partialDispatch", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/KeyDispatchCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c30::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/KeyDispatchCodec", "codec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.new_object("com/mojang/serialization/codecs/KeyDispatchCodec")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s3a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
s5a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c64::m1, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s4a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.enter(crate::m9_library_datafixerupper::c30::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c128::m35, descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/MapCodec").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c128::m29, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapCodec$10")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c62::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapCodec$11")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c98::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapCodec")?;
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("\u{1}[flatXmapped]", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("\u{1}[xmapped]", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/MapCodec",
    super_name: "com/mojang/serialization/CompressorHolder",
    interfaces: &["com/mojang/serialization/MapDecoder", "com/mojang/serialization/MapEncoder"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assumeMapUnsafe", descriptor: "(Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Codec<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forGetter", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<O:Ljava/lang/Object;>(Ljava/util/function/Function<TO;TA;>;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/MapEncoder<TA;>;Lcom/mojang/serialization/MapDecoder<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/MapEncoder<TA;>;Lcom/mojang/serialization/MapDecoder<TA;>;Ljava/util/function/Supplier<Ljava/lang/String;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "recursive", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/lang/String;Ljava/util/function/Function<Lcom/mojang/serialization/Codec<TA;>;Lcom/mojang/serialization/MapCodec<TA;>;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "codec", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stable", descriptor: "()Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "deprecated", descriptor: "(I)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "xmap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+TS;>;Ljava/util/function/Function<-TS;+TA;>;)Lcom/mojang/serialization/MapCodec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatXmap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+TS;>;>;Ljava/util/function/Function<-TS;+Lcom/mojang/serialization/DataResult<+TA;>;>;)Lcom/mojang/serialization/MapCodec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "validate", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Function<TA;Lcom/mojang/serialization/DataResult<TA;>;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dependent", descriptor: "(Lcom/mojang/serialization/MapCodec;Ljava/util/function/Function;Ljava/util/function/BiFunction;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/MapCodec<TE;>;Ljava/util/function/Function<TA;Lcom/mojang/datafixers/util/Pair<TE;Lcom/mojang/serialization/MapCodec<TE;>;>;>;Ljava/util/function/BiFunction<TA;TE;TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatch", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchStable", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "partialDispatch", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+Lcom/mojang/serialization/DataResult<+TA;>;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+Lcom/mojang/serialization/MapCodec<+TE;>;>;>;)Lcom/mojang/serialization/Codec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dispatchMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-TE;+TA;>;Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/MapCodec<+TE;>;>;)Lcom/mojang/serialization/MapCodec<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keys", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapResult", descriptor: "(Lcom/mojang/serialization/MapCodec$ResultFunction;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/MapCodec$ResultFunction<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/util/function/UnaryOperator;Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/Consumer;Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/UnaryOperator;Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<+TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unit", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unit", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/util/function/Supplier<TA;>;)Lcom/mojang/serialization/MapCodec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unitCodec", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Codec;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unitCodec", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/util/function/Supplier<TA;>;)Lcom/mojang/serialization/Codec<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$unitCodec$6", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$unit$5", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$dispatchStable$4", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$dispatchStable$3", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$flatXmap$2", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$xmap$1", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$of$0", descriptor: "(Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapDecoder;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<A:Ljava/lang/Object;>Lcom/mojang/serialization/CompressorHolder;Lcom/mojang/serialization/MapDecoder<TA;>;Lcom/mojang/serialization/MapEncoder<TA;>;"), annotations: &[] },
    record: &[],
};
