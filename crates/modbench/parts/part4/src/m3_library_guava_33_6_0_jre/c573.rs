#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("com/google/common/collect/ImmutableMapEntry", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/util/AbstractMap$SimpleImmutableEntry", "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = l2a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/util/AbstractMap$SimpleImmutableEntry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/util/AbstractMap$SimpleImmutableEntry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Special, "java/util/AbstractMap$SimpleImmutableEntry", "setValue", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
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
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMapEntry",
    super_name: "java/util/AbstractMap$SimpleImmutableEntry",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "createEntryArray", descriptor: "(I)[Lcom/google/common/collect/ImmutableMapEntry;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TK;TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getNextInKeyBucket", descriptor: "()Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getNextInValueBucket", descriptor: "()Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isReusable", descriptor: "()Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x20, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/util/AbstractMap$SimpleImmutableEntry<TK;TV;>;"), annotations: &[] },
    record: &[],
};
