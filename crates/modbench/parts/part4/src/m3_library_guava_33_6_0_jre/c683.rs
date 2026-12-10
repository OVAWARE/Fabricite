#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3j: i64 = 0i64;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s1a = rt.new_ref_array("com/google/common/collect/Multiset$Entry", s1i)?;
s0a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/google/common/collect/Multiset$Entry;")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m8, &[Value::I(s0i)]))?.r();
l2a = s0a.take();
s0j = 0i64;
l3j = s0j;
s0i = 0i32;
l5i = s0i;
pc = 25; continue 'run;
}
25 => {
s0i = l5i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 104; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l1a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0j = l3j;
s1i = l7i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l3j = s0j;
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = l2a.clone();
s1a = l8a.clone();
s2i = l7i;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multisets$ImmutableEntry"));
if s0i != 0 { pc = 98; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l1a.clone();
s1i = l5i;
s2a = l8a.clone();
s3i = l7i;
s2a = rt.init("com/google/common/collect/Multisets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c897::m5, &[Value::R(s2a.clone()), Value::I(s3i)]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 98; continue 'run;
}
98 => {
l5i = l5i.wrapping_add(1i32);
pc = 25; continue 'run;
}
104 => {
s0a = rt.new_object("com/google/common/collect/JdkBackedImmutableMultiset")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m21, &[Value::R(s3a.clone())]))?.r();
s4j = l3j;
rt.enter(crate::m3_library_guava_33_6_0_jre::c683::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::J(s4j)])?;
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
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3j = args.get(3).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c597::m14, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableMultiset", "delegateMap", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableMultiset", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1j = l3j;
rt.put_field("com/google/common/collect/JdkBackedImmutableMultiset", "size", &s0a, Value::J(s1j))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMultiset", "delegateMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMultiset", "elementSet", "Lcom/google/common/collect/ImmutableSet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/ImmutableMultiset$ElementSet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/JdkBackedImmutableMultiset", "entries", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
s4a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c593::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/JdkBackedImmutableMultiset", "elementSet", &s1a, Value::R(s2a.clone()))?;
pc = 30; continue 'run;
}
29 => {
s0a = l1a.clone();
pc = 30; continue 'run;
}
30 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMultiset", "entries", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0j = rt.get_field("com/google/common/collect/JdkBackedImmutableMultiset", "size", "J", &s0a)?.j();
s0i = rt.init("com/google/common/primitives/Ints").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1576::m3, &[Value::J(s0j)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c597::m30, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/JdkBackedImmutableMultiset", "elementSet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/JdkBackedImmutableMultiset",
    super_name: "com/google/common/collect/ImmutableMultiset",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Ljava/util/Collection;)Lcom/google/common/collect/ImmutableMultiset;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<+Lcom/google/common/collect/Multiset$Entry<+TE;>;>;)Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;Lcom/google/common/collect/ImmutableList;J)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Map<TE;Ljava/lang/Integer;>;Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Multiset$Entry<TE;>;>;J)V"), annotations: &[] }, default: None },
        MethodInfo { name: "count", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "elementSet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getEntry", descriptor: "(I)Lcom/google/common/collect/Multiset$Entry;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(I)Lcom/google/common/collect/Multiset$Entry<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "elementSet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "delegateMap", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<TE;Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "entries", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Multiset$Entry<TE;>;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "elementSet", descriptor: "Lcom/google/common/collect/ImmutableSet;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] },
    record: &[],
};
