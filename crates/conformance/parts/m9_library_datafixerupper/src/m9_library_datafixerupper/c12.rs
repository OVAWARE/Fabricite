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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m5, &[Value::R(s0a.clone())]))?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$lift1$2", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;" }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l5a.clone();
s4a = l6a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c12::m16, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]);
s3a = l0a.clone();
s4a = l4a.clone();
s5a = l5a.clone();
s6a = l6a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$ap2$4", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;" }, vec![Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())]);
s4a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$3")?;
s5a = s4a.clone(); 
s6a = l0a.clone();
s7a = l4a.clone();
s8a = l5a.clone();
s9a = l6a.clone();
rt.enter(crate::m9_library_datafixerupper::c41::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
rt.enter(crate::m9_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l4a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3a = l6a.clone();
s4a = l7a.clone();
s5a = l8a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c12::m14, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]);
s3a = l0a.clone();
s4a = l5a.clone();
s5a = l6a.clone();
s6a = l7a.clone();
s7a = l8a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$ap3$6", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;" }, vec![Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())]);
s4a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$5")?;
s5a = s4a.clone(); 
s6a = l0a.clone();
s7a = l5a.clone();
s8a = l6a.clone();
s9a = l7a.clone();
s10a = l8a.clone();
rt.enter(crate::m9_library_datafixerupper::c27::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
rt.enter(crate::m9_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = l4a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l9a = s0a.take();
s0a = l5a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l10a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s3a = l7a.clone();
s4a = l8a.clone();
s5a = l9a.clone();
s6a = l10a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c12::m12, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())]);
s3a = l0a.clone();
s4a = l6a.clone();
s5a = l7a.clone();
s6a = l8a.clone();
s7a = l9a.clone();
s8a = l10a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$ap4$8", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;" }, vec![Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())]);
s4a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7")?;
s5a = s4a.clone(); 
s6a = l0a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
rt.enter(crate::m9_library_datafixerupper::c13::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone())])?;
rt.enter(crate::m9_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
l4a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$map$9", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;" }, vec![Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]);
s4a = l3a.clone();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s4a)?.r();
s5a = l1a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapDecoder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.enter(crate::m9_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l3a.clone();
s5a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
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
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l7a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l8a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l9a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l10a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l12a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l13a = s0a.take();
s0a = l5a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l14a = s0a.take();
s0a = l5a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l15a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l7a.clone();
s4a = l8a.clone();
s5a = l9a.clone();
s6a = l10a.clone();
s7a = l11a.clone();
s8a = l12a.clone();
s9a = l13a.clone();
s10a = l14a.clone();
s11a = l15a.clone();
rt.enter(crate::m9_library_datafixerupper::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone())])?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Function4")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s2a)?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s3a)?.r();
s4a = l5a.clone();
s3a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l4a.clone();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s4a)?.r();
s5a = l5a.clone();
s4a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/datafixers/util/Function4", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l6a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l7a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l9a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l10a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l11a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l12a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$6")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l6a.clone();
s4a = l7a.clone();
s5a = l8a.clone();
s6a = l9a.clone();
s7a = l10a.clone();
s8a = l11a.clone();
s9a = l12a.clone();
rt.enter(crate::m9_library_datafixerupper::c25::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Function3")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s2a)?.r();
s3a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s3a)?.r();
s4a = l4a.clone();
s3a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/datafixers/util/Function3", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l5a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l6a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l8a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l9a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$4")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l5a.clone();
s4a = l6a.clone();
s5a = l7a.clone();
s6a = l8a.clone();
s7a = l9a.clone();
rt.enter(crate::m9_library_datafixerupper::c14::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/function/BiFunction")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s2a)?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l4a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c12::m19, descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s3a = l0a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance", name: "lambda$lift1$1", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;" }, vec![Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]);
s4a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$1")?;
s5a = s4a.clone(); 
s6a = l0a.clone();
s7a = l4a.clone();
s8a = l3a.clone();
rt.enter(crate::m9_library_datafixerupper::c26::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
rt.enter(crate::m9_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/MapEncoder")?;
l5a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l6a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l4a.clone();
s4a = l5a.clone();
s5a = l6a.clone();
rt.enter(crate::m9_library_datafixerupper::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/function/Function")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/Applicative"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stable", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "deprecated", descriptor: "(Ljava/lang/Object;I)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(TA;I)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "point", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(TA;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "point", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lift1", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Ljava/util/function/Function;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;Ljava/util/function/Function<TA;TR;>;>;)Ljava/util/function/Function<Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap2", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;Ljava/util/function/BiFunction<TA;TB;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TA;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TB;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap3", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;Lcom/mojang/datafixers/util/Function3<TT1;TT2;TT3;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT1;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT2;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT3;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap4", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;Lcom/mojang/datafixers/util/Function4<TT1;TT2;TT3;TT4;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT1;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT2;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT3;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT4;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TR;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TT;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$9", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap4$8", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap4$7", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap3$6", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap3$5", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap2$4", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap2$3", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lift1$2", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lift1$1", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lift1$0", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<O:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/Applicative<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance$Mu<TO;>;>;"), annotations: &[] },
    record: &[],
};
