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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "size", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "asMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
46 => {
pc = 15; continue 'run;
}
49 => {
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "asMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 32; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = 1i32;
pc = 33; continue 'run;
}
32 => {
s0i = 0i32;
pc = 33; continue 'run;
}
33 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMultimap", "entries", "Ljava/util/Collection;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "createEntries", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/AbstractMultimap", "entries", &s1a, Value::R(s2a.clone()))?;
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMultimap", "keys", "Lcom/google/common/collect/Multiset;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "createKeys", "()Lcom/google/common/collect/Multiset;", &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/AbstractMultimap", "keys", &s1a, Value::R(s2a.clone()))?;
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMultimap", "values", "Ljava/util/Collection;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "createValues", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/AbstractMultimap", "values", &s1a, Value::R(s2a.clone()))?;
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "entries", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m2"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "valueIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "size", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s2i = 0i32;
s0a = rt.invoke(Call::Static, "java/util/Spliterators", "spliterator", "(Ljava/util/Iterator;JI)Ljava/util/Spliterator;", &[Value::R(s0a.clone()), Value::J(s1j), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMultimap", "asMap", "Ljava/util/Map;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "createAsMap", "()Ljava/util/Map;", &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/AbstractMultimap", "asMap", &s1a, Value::R(s2a.clone()))?;
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Multimaps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c875::m41"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "asMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMultimap", "asMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractMultimap",
    super_name: "java/lang/Object",
    interfaces: &["com/google/common/collect/Multimap"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsValue", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsEntry", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Lcom/google/common/collect/Multimap;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Multimap<+TK;+TV;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Ljava/util/Collection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entries", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Collection<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createEntries", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Collection<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entryIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Iterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySpliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Spliterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Set<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keys", descriptor: "()Lcom/google/common/collect/Multiset;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/Multiset<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeys", descriptor: "()Lcom/google/common/collect/Multiset;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Lcom/google/common/collect/Multiset<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Collection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Collection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "valueIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Iterator<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "valueSpliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Spliterator<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMap", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map<TK;Ljava/util/Collection<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAsMap", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Map<TK;Ljava/util/Collection<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "entries", descriptor: "Ljava/util/Collection;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Ljava/util/Collection<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "keySet", descriptor: "Ljava/util/Set;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Ljava/util/Set<TK;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "keys", descriptor: "Lcom/google/common/collect/Multiset;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/Multiset<TK;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "values", descriptor: "Ljava/util/Collection;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Ljava/util/Collection<TV;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "asMap", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Ljava/util/Map<TK;Ljava/util/Collection<TV;>;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x420, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lcom/google/common/collect/Multimap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
