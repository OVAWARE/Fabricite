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
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/collect/AbstractMapBasedMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c319::m17, &[Value::R(s1a.clone())]))?.r();
s1a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "entryIterator", &s0a, Value::R(s1a.clone()))?;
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
s0i = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "occurrencesLeft", "I", &s0a)?.i();
if s0i > 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "entryIterator", "Ljava/util/Iterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = 1i32;
pc = 24; continue 'run;
}
23 => {
s0i = 0i32;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "occurrencesLeft", "I", &s0a)?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "entryIterator", "Ljava/util/Iterator;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Map$Entry")?;
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "currentEntry", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "currentEntry", "Ljava/util/Map$Entry;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Count")?;
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "occurrencesLeft", &s0a, Value::I(s1i))?;
pc = 42; continue 'run;
}
42 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "occurrencesLeft", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "occurrencesLeft", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "canRemove", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "currentEntry", "Ljava/util/Map$Entry;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "canRemove", "Z", &s0a)?.i();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c366::m4, &[Value::I(s0i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "currentEntry", "Ljava/util/Map$Entry;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i > 0 { pc = 41; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = rt.new_object("java/util/ConcurrentModificationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ConcurrentModificationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "currentEntry", "Ljava/util/Map$Entry;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
s1i = -1i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "addAndGet", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 69; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "entryIterator", "Ljava/util/Iterator;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/Iterator", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "this$0", "Lcom/google/common/collect/AbstractMapBasedMultiset;", &s0a)?.r();
s0j = rt.init("com/google/common/collect/AbstractMapBasedMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c319::m18, &[Value::R(s0a.clone())]))?.j();
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator", "canRemove", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Iterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/AbstractMapBasedMultiset;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "entryIterator", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Iterator<Ljava/util/Map$Entry<TE;Lcom/google/common/collect/Count;>;>;"), annotations: &[] } }, FieldInfo { name: "currentEntry", descriptor: "Ljava/util/Map$Entry;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Map$Entry<TE;Lcom/google/common/collect/Count;>;"), annotations: &[] } }, FieldInfo { name: "occurrencesLeft", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "canRemove", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/AbstractMapBasedMultiset;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Ljava/util/Iterator<TE;>;"), annotations: &[] },
    record: &[],
};
