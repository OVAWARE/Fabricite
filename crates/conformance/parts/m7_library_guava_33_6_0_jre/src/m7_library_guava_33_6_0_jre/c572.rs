#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
rt.enter(crate::m7_library_guava_33_6_0_jre::c573::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/ImmutableMapEntry$NonTerminalImmutableMapEntry", "nextInKeyBucket", &s0a, Value::R(s1a.clone()))?;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMapEntry$NonTerminalImmutableMapEntry", "nextInKeyBucket", "Lcom/google/common/collect/ImmutableMapEntry;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMapEntry$NonTerminalImmutableMapEntry",
    super_name: "com/google/common/collect/ImmutableMapEntry",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Lcom/google/common/collect/ImmutableMapEntry;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TK;TV;Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getNextInKeyBucket", descriptor: "()Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isReusable", descriptor: "()Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "nextInKeyBucket", descriptor: "Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] },
    record: &[],
};
