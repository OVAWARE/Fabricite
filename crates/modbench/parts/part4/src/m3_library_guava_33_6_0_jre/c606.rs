#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "size", "Ljava/lang/Integer;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 88; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0j = 0i64;
l2j = s0j;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 75; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l5a = s0a.take();
s0j = l2j;
s1a = l5a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
s1a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l2j = s0j;
s0j = l2j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 72; continue 'run; }
pc = 69; continue 'run;
}
69 => {
pc = 75; continue 'run;
}
72 => {
pc = 23; continue 'run;
}
75 => {
s0a = l0a.clone();
s1j = l2j;
s1i = rt.init("com/google/common/primitives/Ints").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1576::m3, &[Value::J(s1j)]))?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet", "size", &s1a, Value::R(s2a.clone()))?;
l1a = s0a.take();
pc = 88; continue 'run;
}
88 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$AsSet$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c604::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$AsSet$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c605::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "subRangeSet", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "asSet", "(Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s2i)]))?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "subSet", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 21; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l4i;
if s0i != 0 { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m41, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s2i)]))?.r();
s3a = l3a.clone();
s4i = l4i;
s4a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s4i)]))?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "subSet", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s2i)]))?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m12, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "subSet", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l1a.clone();
s0a = match rt.check_cast(s0a.take(), "java/lang/Comparable") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
20 => {
l2a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 20; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3j: i64 = 0i64;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l2a = s0a.take();
s0j = 0i64;
l3j = s0j;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 100; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l6a = s0a.take();
s0a = l6a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 81; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0j = l3j;
s1a = l6a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
s1a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s2a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "indexOf", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
s0i = rt.init("com/google/common/primitives/Ints").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1576::m3, &[Value::J(s0j)]))?.i();
return Ok(Value::I(s0i));
}
81 => {
s0j = l3j;
s1a = l6a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
s1a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l3j = s0j;
pc = 30; continue 'run;
}
100 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("impossible"));
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
110 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/DescendingImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c432::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$AsSetSerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s2a)?.r();
s2a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s2a.clone())]))?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c607::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Use SerializedForm"));
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "tailSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = l2i;
s3a = l3a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/Comparable")?;
s4i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "subSetImpl", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "headSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$AsSet",
    super_name: "com/google/common/collect/ImmutableSortedSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet;Lcom/google/common/collect/DiscreteDomain;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;Z)Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;ZTC;Z)Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;Z)Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createDescendingSet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet$AsSet;)Lcom/google/common/collect/DiscreteDomain;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "domain", descriptor: "Lcom/google/common/collect/DiscreteDomain;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/DiscreteDomain<TC;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "Ljava/lang/Integer;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] },
    record: &[],
};
