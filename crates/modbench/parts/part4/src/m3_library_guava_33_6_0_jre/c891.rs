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
rt.enter(crate::m3_library_guava_33_6_0_jre::c972::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multiset$Entry"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s0a.clone())])?.i();
if s0i > 0 { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
23 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$EntrySet", "multiset", "()Lcom/google/common/collect/Multiset;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "count", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0i = 1i32;
pc = 54; continue 'run;
}
53 => {
s0i = 0i32;
pc = 54; continue 'run;
}
54 => {
return Ok(Value::I(s0i));
}
55 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multiset$Entry"));
if s0i == 0 { pc = 50; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
if s0i == 0 { pc = 50; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$EntrySet", "multiset", "()Lcom/google/common/collect/Multiset;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l3a.clone();
s2i = l4i;
s3i = 0i32;
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "setCount", "(Ljava/lang/Object;II)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
50 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$EntrySet", "multiset", "()Lcom/google/common/collect/Multiset;", &[Value::R(s0a.clone())])?.r();
rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "clear", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Multisets$EntrySet",
    super_name: "com/google/common/collect/Sets$ImprovedAbstractSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "multiset", descriptor: "()Lcom/google/common/collect/Multiset;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/Sets$ImprovedAbstractSet<Lcom/google/common/collect/Multiset$Entry<TE;>;>;"), annotations: &[] },
    record: &[],
};
