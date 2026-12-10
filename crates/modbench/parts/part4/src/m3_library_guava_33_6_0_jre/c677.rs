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
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Iterator")?;
rt.put_field("com/google/common/collect/Iterators$PeekingImpl", "iterator", &s0a, Value::R(s1a.clone()))?;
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
s0i = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", "Z", &s0a)?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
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
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", "Z", &s0a)?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "peekedElement", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/Iterators$PeekingImpl", "peekedElement", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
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
s0i = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", "Z", &s0a)?.i();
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
s1a = Some(rt.intern("Can't remove after you've peeked at next"));
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m27"), &[Value::I(s0i), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "iterator", "Ljava/util/Iterator;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/Iterator", "remove", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", "Z", &s0a)?.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "iterator", "Ljava/util/Iterator;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/Iterators$PeekingImpl", "peekedElement", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/Iterators$PeekingImpl", "hasPeeked", &s0a, Value::I(s1i))?;
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$PeekingImpl", "peekedElement", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Iterators$PeekingImpl",
    super_name: "java/lang/Object",
    interfaces: &["com/google/common/collect/PeekingIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Iterator<+TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "iterator", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Iterator<+TE;>;"), annotations: &[] } }, FieldInfo { name: "hasPeeked", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "peekedElement", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("TE;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Ljava/lang/Object;Lcom/google/common/collect/PeekingIterator<TE;>;"), annotations: &[] },
    record: &[],
};
