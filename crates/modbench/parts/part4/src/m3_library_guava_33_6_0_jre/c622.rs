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
rt.enter(crate::m3_library_guava_33_6_0_jre::c585::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "valueComparator", "Ljava/util/Comparator;", &s0a)?.r();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l1i;
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m21, &[Value::I(s0i)]))?.r();
pc = 26; continue 'run;
}
14 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedSet$Builder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "valueComparator", "Ljava/util/Comparator;", &s2a)?.r();
s3i = l1i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c635::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
pc = 26; continue 'run;
}
26 => {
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
s2a = l2a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c585::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "builderMap", "Ljava/util/Map;", &s0a)?.r();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/collect/ImmutableSetMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c624::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "builderMap", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "keyComparator", "Ljava/util/Comparator;", &s0a)?.r();
if s0a.is_none() { pc = 43; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "keyComparator", "Ljava/util/Comparator;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "onKeys", "()Lcom/google/common/collect/Ordering;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "immutableSortedCopy", "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
pc = 43; continue 'run;
}
43 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSetMultimap$Builder", "valueComparator", "Ljava/util/Comparator;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableSetMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c624::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSetMultimap$Builder", "build", "()Lcom/google/common/collect/ImmutableSetMultimap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSetMultimap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSetMultimap$Builder",
    super_name: "com/google/common/collect/ImmutableMultimap$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newValueCollectionBuilderWithExpectedSize", descriptor: "(I)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(I)Lcom/google/common/collect/ImmutableCollection$Builder<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "expectedValueCollectionSize", descriptor: "(ILjava/lang/Iterable;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(ILjava/lang/Iterable<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "expectedValuesPerKey", descriptor: "(I)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: Some("(TK;[TV;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Lcom/google/common/collect/Multimap;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Multimap<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderKeysBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderValuesBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSetMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableSetMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSetMultimap;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSetMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableMultimap;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orderValuesBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orderKeysBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Lcom/google/common/collect/Multimap;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "expectedValuesPerKey", descriptor: "(I)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] },
    record: &[],
};
