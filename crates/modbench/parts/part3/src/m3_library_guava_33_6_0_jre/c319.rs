#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c327::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m1, &[Value::I(s0i)]))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c327::m16, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = rt.new_object("com/google/common/collect/AbstractMapBasedMultiset$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c315::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = rt.new_object("com/google/common/collect/AbstractMapBasedMultiset$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c317::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Mod { code: crate::m3_library_guava_33_6_0_jre::c319::m19, descriptor: "(Ljava/util/function/ObjIntConsumer;Ljava/lang/Object;Lcom/google/common/collect/Count;)V", is_static: true }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "java/util/Map", "forEach", "(Ljava/util/function/BiConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 42; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l2a = s0a.take();
s0a = l2a.clone();
s1i = 0i32;
rt.invoke(Call::Virtual, "com/google/common/collect/Count", "set", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 15; continue 'run;
}
42 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/Map", "clear", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1j = 0i64;
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s0a, Value::J(s1j))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s0a)?.j();
s0i = rt.init("com/google/common/primitives/Ints").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1576::m3"), &[Value::J(s0j)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/AbstractMapBasedMultiset$MapBasedMultisetIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c318::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m75"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 0i32;
pc = 24; continue 'run;
}
20 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMapBasedMultiset", "count", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
10 => {
s0i = l2i;
if s0i <= 0 { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
pc = 19; continue 'run;
}
18 => {
s0i = 0i32;
pc = 19; continue 'run;
}
19 => {
s1a = Some(rt.intern("occurrences cannot be negative: %s"));
s2i = l2i;
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m5, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 68; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = rt.new_object("com/google/common/collect/Count")?;
s3a = s2a.clone(); 
s4i = l2i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c416::m0, &[Value::R(s3a.clone()), Value::I(s4i)])?;
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 108; continue 'run;
}
68 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s0j = s0i as i64;
s1i = l2i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l5j = s0j;
s0j = l5j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 95; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0i = 1i32;
pc = 96; continue 'run;
}
95 => {
s0i = 0i32;
pc = 96; continue 'run;
}
96 => {
s1a = Some(rt.intern("too many occurrences: %s"));
s2j = l5j;
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m6, &[Value::I(s0i), Value::R(s1a.clone()), Value::J(s2j)]))?;
s0a = l3a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "com/google/common/collect/Count", "add", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 108; continue 'run;
}
108 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s1a)?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s0a, Value::J(s1j))?;
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractMapBasedMultiset", "count", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
10 => {
s0i = l2i;
if s0i <= 0 { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
pc = 19; continue 'run;
}
18 => {
s0i = 0i32;
pc = 19; continue 'run;
}
19 => {
s1a = Some(rt.intern("occurrences cannot be negative: %s"));
s2i = l2i;
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m5, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 45; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
45 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s1i = l2i;
if s0i <= s1i { pc = 63; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = l2i;
l5i = s0i;
pc = 78; continue 'run;
}
63 => {
s0i = l4i;
l5i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 78; continue 'run;
}
78 => {
s0a = l3a.clone();
s1i = l5i;
s1i = s1i.wrapping_neg();
rt.invoke(Call::Virtual, "com/google/common/collect/Count", "add", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s1a)?.j();
s2i = l5i;
s2j = s2i as i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s0a, Value::J(s1j))?;
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1a = Some(rt.intern("count"));
s0i = rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c366::m1, &[Value::I(s0i), Value::R(s1a.clone())]))?.i();
s0i = l2i;
if s0i != 0 { pc = 35; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l3a = s0a.take();
s0a = l3a.clone();
s1i = l2i;
s0i = rt.init("com/google/common/collect/AbstractMapBasedMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c319::m14, &[Value::R(s0a.clone()), Value::I(s1i)]))?.i();
l4i = s0i;
pc = 79; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Count")?;
l3a = s0a.take();
s0a = l3a.clone();
s1i = l2i;
s0i = rt.init("com/google/common/collect/AbstractMapBasedMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c319::m14, &[Value::R(s0a.clone()), Value::I(s1i)]))?.i();
l4i = s0i;
s0a = l3a.clone();
if s0a.is_some() { pc = 79; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = rt.new_object("com/google/common/collect/Count")?;
s3a = s2a.clone(); 
s4i = l2i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c416::m0, &[Value::R(s3a.clone()), Value::I(s4i)])?;
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s1a)?.j();
s2i = l2i;
s3i = l4i;
s2i = s2i.wrapping_sub(s3i);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s0a, Value::J(s1j))?;
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "getAndSet", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Stream data required"));
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s1a)?.j();
s2j = l1j;
s1j = s1j.wrapping_sub(s2j);
{ let t0 = s0a.clone(); let t1 = s1j; s0j = t1; s1a = t0.clone(); s2j = t1; }
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s1a, Value::J(s2j))?;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "backingMap", "Ljava/util/Map;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/AbstractMapBasedMultiset", "size", "J", &s1a)?.j();
{ let t0 = s0a.clone(); let t1 = s1j; s0j = t1; s1a = t0.clone(); s2j = t1; }
s3j = 1i64;
s2j = s2j.wrapping_sub(s3j);
rt.put_field("com/google/common/collect/AbstractMapBasedMultiset", "size", &s1a, Value::J(s2j))?;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/Count", "get", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Interface, "java/util/function/ObjIntConsumer", "accept", "(Ljava/lang/Object;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractMapBasedMultiset",
    super_name: "com/google/common/collect/AbstractMultiset",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/util/Map<TE;Lcom/google/common/collect/Count;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "setBackingMap", descriptor: "(Ljava/util/Map;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Map<TE;Lcom/google/common/collect/Count;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<Lcom/google/common/collect/Multiset$Entry<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "elementIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Iterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entryIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Iterator<Lcom/google/common/collect/Multiset$Entry<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachEntry", descriptor: "(Ljava/util/function/ObjIntConsumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/ObjIntConsumer<-TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distinctElements", descriptor: "()I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "count", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;I)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;I)I", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setCount", descriptor: "(Ljava/lang/Object;I)I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "getAndSet", descriptor: "(Lcom/google/common/collect/Count;I)I", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObjectNoData", descriptor: "()V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$022", descriptor: "(Lcom/google/common/collect/AbstractMapBasedMultiset;J)J", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/collect/AbstractMapBasedMultiset;)Ljava/util/Map;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$010", descriptor: "(Lcom/google/common/collect/AbstractMapBasedMultiset;)J", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$forEachEntry$0", descriptor: "(Ljava/util/function/ObjIntConsumer;Ljava/lang/Object;Lcom/google/common/collect/Count;)V", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "backingMap", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Ljava/util/Map<TE;Lcom/google/common/collect/Count;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x82, signature: None, annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-2250766705698539974)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x420, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/AbstractMultiset<TE;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
