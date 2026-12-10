#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 4i32;
rt.put_field("com/google/common/collect/ImmutableMultimap$Builder", "expectedValuesPerKey", &s0a, Value::I(s1i))?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "builderMap", "Ljava/util/Map;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.init("com/google/common/collect/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c914::m5, &[]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableMultimap$Builder", "builderMap", &s0a, Value::R(s1a.clone()))?;
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m49, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "ensureBuilderMapNonNull", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableCollection$Builder")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 44; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "expectedValuesPerKey", "I", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "newValueCollectionBuilderWithExpectedSize", "(I)Lcom/google/common/collect/ImmutableCollection$Builder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMultimap$Builder", "ensureBuilderMapNonNull", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 44; continue 'run;
}
44 => {
s0a = l3a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "builderMap", "Ljava/util/Map;", &s0a)?.r();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/collect/ImmutableListMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "builderMap", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "keyComparator", "Ljava/util/Comparator;", &s0a)?.r();
if s0a.is_none() { pc = 43; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "keyComparator", "Ljava/util/Comparator;", &s0a)?.r();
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
s1a = rt.get_field("com/google/common/collect/ImmutableMultimap$Builder", "valueComparator", "Ljava/util/Comparator;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableListMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMultimap$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureBuilderMapNonNull", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Map<TK;Lcom/google/common/collect/ImmutableCollection$Builder<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newValueCollectionBuilderWithExpectedSize", descriptor: "(I)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(I)Lcom/google/common/collect/ImmutableCollection$Builder<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "expectedValuesPerKey", descriptor: "(I)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "expectedValueCollectionSize", descriptor: "(ILjava/lang/Iterable;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(ILjava/lang/Iterable<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: Some("(TK;[TV;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Lcom/google/common/collect/Multimap;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Multimap<+TK;+TV;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderKeysBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderValuesBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMultimap$Builder;)Lcom/google/common/collect/ImmutableMultimap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;)Lcom/google/common/collect/ImmutableMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableMultimap;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableMultimap<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "builderMap", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Map<TK;Lcom/google/common/collect/ImmutableCollection$Builder<TV;>;>;"), annotations: &[] } }, FieldInfo { name: "keyComparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Comparator<-TK;>;"), annotations: &[] } }, FieldInfo { name: "valueComparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Comparator<-TV;>;"), annotations: &[] } }, FieldInfo { name: "expectedValuesPerKey", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;"],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[] }] },
    record: &[],
};
