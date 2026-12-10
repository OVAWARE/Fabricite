#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l2a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap", "entrySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l6a = s0a.take();
s0a = l2a.clone();
s1i = l4i;
s2a = l6a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l3a.clone();
s1i = l4i;
s2a = l6a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l4i = l4i.wrapping_add(1i32);
pc = 32; continue 'run;
}
82 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/ImmutableMap$SerializedForm", "keys", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/ImmutableMap$SerializedForm", "values", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$SerializedForm", "keys", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ImmutableSet"));
if s0i != 0 { pc = 15; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$SerializedForm", "legacyReadResolve", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$SerializedForm", "keys", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableSet")?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$SerializedForm", "values", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableCollection")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$SerializedForm", "makeBuilder", "(I)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 52; continue 'run;
}
52 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l3a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 52; continue 'run;
}
78 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "buildOrThrow", "()Lcom/google/common/collect/ImmutableMap;", &[Value::R(s0a.clone())])?.r();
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
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$SerializedForm", "keys", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$SerializedForm", "values", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$SerializedForm", "makeBuilder", "(I)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 26; continue 'run;
}
26 => {
s0i = l4i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l2a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4i = l4i.wrapping_add(1i32);
pc = 26; continue 'run;
}
52 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "buildOrThrow", "()Lcom/google/common/collect/ImmutableMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMap$Builder")?;
s1a = s0a.clone(); 
s2i = l1i;
rt.enter(crate::m7_library_guava_33_6_0_jre::c563::m1, &[Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMap$SerializedForm",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMap<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "legacyReadResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeBuilder", descriptor: "(I)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(I)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "USE_LEGACY_SERIALIZATION", descriptor: "Z", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "keys", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "values", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/J2ktIncompatible;"],
    meta: Meta { access: 0x20, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
