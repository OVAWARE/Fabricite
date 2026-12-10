#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m5_library_datafixerupper::c5::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c570::m15"), &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "buildKeepingLast", "()Lcom/google/common/collect/ImmutableMap;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JavaOps$FixedMapBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "mergeToMap", "(Ljava/lang/Object;Ljava/util/Map;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s2a = l2a.clone();
s3a = l3a.clone();
s3a = rt.check_cast(s3a.take(), "com/google/common/collect/ImmutableMap$Builder")?;
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JavaOps$FixedMapBuilder", "append", "(Ljava/lang/Object;Ljava/lang/Object;Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/ImmutableMap$Builder")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JavaOps$FixedMapBuilder", "build", "(Lcom/google/common/collect/ImmutableMap$Builder;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JavaOps$FixedMapBuilder", "initBuilder", "()Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/JavaOps$FixedMapBuilder",
    super_name: "com/mojang/serialization/RecordBuilder$AbstractUniversalBuilder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "initBuilder", descriptor: "()Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Lcom/google/common/collect/ImmutableMap$Builder<TT;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "append", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(TT;TT;Lcom/google/common/collect/ImmutableMap$Builder<TT;TT;>;)Lcom/google/common/collect/ImmutableMap$Builder<TT;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Lcom/google/common/collect/ImmutableMap$Builder<TT;TT;>;TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "append", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "initBuilder", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Lcom/mojang/serialization/RecordBuilder$AbstractUniversalBuilder<TT;Lcom/google/common/collect/ImmutableMap$Builder<TT;TT;>;>;"), annotations: &[] },
    record: &[],
};
