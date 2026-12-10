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
rt.put_field("com/google/common/collect/ImmutableMapValues$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m7_library_guava_33_6_0_jre::c1143::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMapValues$1", "this$0", "Lcom/google/common/collect/ImmutableMapValues;", &s1a)?.r();
s1a = rt.init("com/google/common/collect/ImmutableMapValues").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c582::m10, &[Value::R(s1a.clone())]))?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap", "entrySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableMapValues$1", "entryItr", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMapValues$1", "entryItr", "Lcom/google/common/collect/UnmodifiableIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/ImmutableMapValues$1", "entryItr", "Lcom/google/common/collect/UnmodifiableIterator;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMapValues$1",
    super_name: "com/google/common/collect/UnmodifiableIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableMapValues;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "entryItr", descriptor: "Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/collect/UnmodifiableIterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/ImmutableMapValues;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/UnmodifiableIterator<TV;>;"), annotations: &[] },
    record: &[],
};
