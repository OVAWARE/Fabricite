#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$2$1", "val$mapEntry", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$2$1", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c888::m0"), &[Value::R(s0a.clone())])?;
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
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$2$1", "val$mapEntry", "Ljava/util/Map$Entry;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$2$1", "val$mapEntry", "Ljava/util/Map$Entry;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 56; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$2$1", "this$1", "Lcom/google/common/collect/AbstractMapBasedMultiset$2;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$2", "this$0", "Lcom/google/common/collect/AbstractMapBasedMultiset;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/AbstractMapBasedMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c319::m17, &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMapBasedMultiset$2$1", "getElement", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 56; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
56 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 64; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0i = 0i32;
pc = 68; continue 'run;
}
64 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
pc = 68; continue 'run;
}
68 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractMapBasedMultiset$2$1",
    super_name: "com/google/common/collect/Multisets$AbstractEntry",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/AbstractMapBasedMultiset$2;Ljava/util/Map$Entry;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElement", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "getCount", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$mapEntry", descriptor: "Ljava/util/Map$Entry;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$1", descriptor: "Lcom/google/common/collect/AbstractMapBasedMultiset$2;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/Multisets$AbstractEntry<TE;>;"), annotations: &[] },
    record: &[],
};
