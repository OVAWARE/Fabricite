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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m1, &[]))?.r();
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Iterator")?;
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s0a)?.r();
if s0a.is_none() { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 59; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
if s0a.is_none() { pc = 57; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Deque", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 57; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Deque", "removeFirst", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Iterator")?;
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", &s0a, Value::R(s1a.clone()))?;
pc = 0; continue 'run;
}
57 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Iterator")?;
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 162; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m3_library_guava_33_6_0_jre::c673::m1, &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s0a)?.r();
if s0a.is_some() { pc = 35; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
35 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Iterator")?;
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Iterators$ConcatenatedIterator"));
if s0i == 0 { pc = 0; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Iterators$ConcatenatedIterator")?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s1a)?.r();
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
if s0a.is_some() { pc = 95; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayDeque")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayDeque", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", &s0a, Value::R(s1a.clone()))?;
pc = 95; continue 'run;
}
95 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s1a)?.r();
rt.invoke(Call::Interface, "java/util/Deque", "addFirst", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
if s0a.is_none() { pc = 151; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Deque", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 151; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "metaIterators", "Ljava/util/Deque;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Deque", "removeLast", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Iterator")?;
rt.invoke(Call::Interface, "java/util/Deque", "addFirst", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 115; continue 'run;
}
151 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", "Ljava/util/Iterator;", &s1a)?.r();
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "topMetaIterator", &s0a, Value::R(s1a.clone()))?;
pc = 0; continue 'run;
}
162 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Iterators$ConcatenatedIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s1a)?.r();
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "toRemove", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "toRemove", "Ljava/util/Iterator;", &s0a)?.r();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("no calls to next() since the last call to remove()"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ConcatenatedIterator", "toRemove", "Ljava/util/Iterator;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/Iterator", "remove", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/Iterators$ConcatenatedIterator", "toRemove", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Iterators$ConcatenatedIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Iterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Iterator<+Ljava/util/Iterator<+TT;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getTopMetaIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Ljava/util/Iterator<+Ljava/util/Iterator<+TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "toRemove", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/Iterator<+TT;>;"), annotations: &[] } }, FieldInfo { name: "iterator", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/Iterator<+TT;>;"), annotations: &[] } }, FieldInfo { name: "topMetaIterator", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/Iterator<+Ljava/util/Iterator<+TT;>;>;"), annotations: &[] } }, FieldInfo { name: "metaIterators", descriptor: "Ljava/util/Deque;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/Deque<Ljava/util/Iterator<+Ljava/util/Iterator<+TT;>;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Iterator<TT;>;"), annotations: &[] },
    record: &[],
};
