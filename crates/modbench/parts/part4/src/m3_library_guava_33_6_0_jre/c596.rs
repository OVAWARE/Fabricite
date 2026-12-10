#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "elements", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
s1a = rt.new_array(b'I', s1i)?;
rt.put_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "counts", &s0a, Value::R(s1a.clone()))?;
s0i = 0i32;
l3i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 46; continue 'run;
}
46 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 100; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "counts", "[I", &s0a)?.r();
s1i = l3i;
s2a = l5a.clone();
s2i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s2a.clone())])?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
l3i = l3i.wrapping_add(1i32);
pc = 46; continue 'run;
}
100 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s0a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.init("com/google/common/collect/LinkedHashMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c692::m1, &[Value::I(s0i)]))?.r();
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 11; continue 'run;
}
11 => {
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 43; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableMultiset$SerializedForm", "counts", "[I", &s2a)?.r();
s3i = l2i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/LinkedHashMultiset", "add", "(Ljava/lang/Object;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l2i = l2i.wrapping_add(1i32);
pc = 11; continue 'run;
}
43 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/ImmutableMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c597::m10, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMultiset$SerializedForm",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/Multiset;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/Multiset<+Ljava/lang/Object;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "elements", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "counts", descriptor: "[I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/J2ktIncompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
