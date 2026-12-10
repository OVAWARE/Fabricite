#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/ImmutableRangeSet", "EMPTY", "Lcom/google/common/collect/ImmutableRangeSet;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/ImmutableRangeSet", "ALL", "Lcom/google/common/collect/ImmutableRangeSet;")?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "encloses", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m3, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ImmutableRangeSet"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableRangeSet")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 55; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "asRanges", "()Ljava/util/Set;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m15, &[Value::R(s2a.clone())]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/TreeRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1131::m2, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c331::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet", "ranges", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet", "complement", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/Range", name: "lowerBound", descriptor: "()Lcom/google/common/collect/Cut;" }, vec![]);
s2a = l1a.clone();
s2a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s2a)?.r();
s3a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s4a = rt.get_static("com/google/common/collect/SortedLists$KeyPresentBehavior", "ANY_PRESENT", "Lcom/google/common/collect/SortedLists$KeyPresentBehavior;")?.r();
s5a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_HIGHER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
s0i = rt.init("com/google/common/collect/SortedLists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c998::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 78; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 78; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
78 => {
s0i = l2i;
if s0i <= 0 { pc = 129; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 129; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 129; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0i = 1i32;
pc = 130; continue 'run;
}
129 => {
s0i = 0i32;
pc = 130; continue 'run;
}
130 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/Range", name: "lowerBound", descriptor: "()Lcom/google/common/collect/Cut;" }, vec![]);
s2a = l1a.clone();
s2a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s2a)?.r();
s3a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s4a = rt.get_static("com/google/common/collect/SortedLists$KeyPresentBehavior", "ANY_PRESENT", "Lcom/google/common/collect/SortedLists$KeyPresentBehavior;")?.r();
s5a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_LOWER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
s0i = rt.init("com/google/common/collect/SortedLists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c998::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i == s1i { pc = 53; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "encloses", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0i = 1i32;
pc = 54; continue 'run;
}
53 => {
s0i = 0i32;
pc = 54; continue 'run;
}
54 => {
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/Range", name: "lowerBound", descriptor: "()Lcom/google/common/collect/Cut;" }, vec![]);
s2a = l1a.clone();
s2a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c422::m17"), &[Value::R(s2a.clone())]))?.r();
s3a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s4a = rt.get_static("com/google/common/collect/SortedLists$KeyPresentBehavior", "ANY_PRESENT", "Lcom/google/common/collect/SortedLists$KeyPresentBehavior;")?.r();
s5a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_LOWER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
s0i = rt.init("com/google/common/collect/SortedLists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c998::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i == s1i { pc = 57; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l3a.clone();
pc = 56; continue 'run;
}
55 => {
s0a = None;
pc = 56; continue 'run;
}
56 => {
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s1a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s3a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m0, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "reverse", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s2a.clone())])?.r();
s3a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m0, &[]))?.r();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "reverse", "()Lcom/google/common/collect/Ordering;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "complement", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
if s0a.is_none() { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "complement", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m3, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 61; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
61 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m23, &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "lazyComplement", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 36; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s2a = s1a.clone(); 
s3a = rt.new_object("com/google/common/collect/ImmutableRangeSet$ComplementRanges")?;
s4a = s3a.clone(); 
s5a = l0a.clone();
s5a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s5a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c609::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s4a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m8, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/ImmutableRangeSet", "lazyComplement", &s1a, Value::R(s2a.clone()))?;
pc = 37; continue 'run;
}
36 => {
s0a = l1a.clone();
pc = 37; continue 'run;
}
37 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "asRanges", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "asRanges", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m21, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m6, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/TreeRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1131::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "complement", "()Lcom/google/common/collect/RangeSet;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "removeAll", "(Lcom/google/common/collect/RangeSet;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/TreeRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1131::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "removeAll", "(Lcom/google/common/collect/RangeSet;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "span", "()Lcom/google/common/collect/Range;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "encloses", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasLowerBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/Range", name: "upperBound", descriptor: "()Lcom/google/common/collect/Cut;" }, vec![]);
s2a = l1a.clone();
s2a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s2a)?.r();
s3a = rt.get_static("com/google/common/collect/SortedLists$KeyPresentBehavior", "FIRST_AFTER", "Lcom/google/common/collect/SortedLists$KeyPresentBehavior;")?.r();
s4a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_HIGHER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
s0i = rt.init("com/google/common/collect/SortedLists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c998::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.i();
l2i = s0i;
pc = 72; continue 'run;
}
70 => {
s0i = 0i32;
l2i = s0i;
pc = 72; continue 'run;
}
72 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasUpperBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 105; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/Range", name: "lowerBound", descriptor: "()Lcom/google/common/collect/Cut;" }, vec![]);
s2a = l1a.clone();
s2a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s2a)?.r();
s3a = rt.get_static("com/google/common/collect/SortedLists$KeyPresentBehavior", "FIRST_PRESENT", "Lcom/google/common/collect/SortedLists$KeyPresentBehavior;")?.r();
s4a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_HIGHER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
s0i = rt.init("com/google/common/collect/SortedLists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c998::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.i();
l3i = s0i;
pc = 113; continue 'run;
}
105 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 113; continue 'run;
}
113 => {
s0i = l3i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l4i;
if s0i != 0 { pc = 127; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
127 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l4i;
s4i = l2i;
s5a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c603::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "span", "()Lcom/google/common/collect/Range;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "encloses", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
22 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m27, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
43 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "span", "()Lcom/google/common/collect/Range;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "canonical", "(Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasLowerBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Neither the DiscreteDomain nor this range set are bounded below"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
43 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasUpperBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 70; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "maxValue", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 70; continue 'run;
}
58 => {
l3a = s0a.take();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Neither the DiscreteDomain nor this range set are bounded above"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$AsSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c606::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/NoSuchElementException") { s0a = Some(thrown.0); pc = 58; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$Builder")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c608::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet$SerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c610::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c331::m12"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c331::m7"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c331::m6"), &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c331::m1"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "subRangeSet", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "complement", "()Lcom/google/common/collect/ImmutableRangeSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "asDescendingSetOfRanges", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet", "asRanges", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/common/collect/ImmutableRangeSet", "EMPTY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m2, &[Value::R(s2a.clone())]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/common/collect/ImmutableRangeSet", "ALL", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet",
    super_name: "com/google/common/collect/AbstractRangeSet",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toImmutableRangeSet", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>()Ljava/util/stream/Collector<Lcom/google/common/collect/Range<TE;>;*Lcom/google/common/collect/ImmutableRangeSet<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable;>()Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable;>(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "all", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<C::Ljava/lang/Comparable;>()Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Lcom/google/common/collect/RangeSet;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable;>(Lcom/google/common/collect/RangeSet<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable<*>;>(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unionOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable<*>;>(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;Lcom/google/common/collect/ImmutableRangeSet;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;Lcom/google/common/collect/ImmutableRangeSet<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "intersects", descriptor: "(Lcom/google/common/collect/Range;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "encloses", descriptor: "(Lcom/google/common/collect/Range;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "rangeContaining", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/Range;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "span", descriptor: "()Lcom/google/common/collect/Range;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/google/common/collect/Range;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lcom/google/common/collect/RangeSet;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Lcom/google/common/collect/Range;)V", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Lcom/google/common/collect/RangeSet;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "asRanges", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asDescendingSetOfRanges", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "complement", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lazyComplement", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "union", descriptor: "(Lcom/google/common/collect/RangeSet;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersection", descriptor: "(Lcom/google/common/collect/RangeSet;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lcom/google/common/collect/RangeSet;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersectRanges", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subRangeSet", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSet", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet$Builder;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable<*>;>()Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "enclosesAll", descriptor: "(Lcom/google/common/collect/RangeSet;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Comparable;)Z", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subRangeSet", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/RangeSet;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "complement", descriptor: "()Lcom/google/common/collect/RangeSet;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asDescendingSetOfRanges", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asRanges", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet;)Lcom/google/common/collect/ImmutableList;", is_static: true, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/common/collect/ImmutableRangeSet<Ljava/lang/Comparable<*>;>;"), annotations: &[] } }, FieldInfo { name: "ALL", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/common/collect/ImmutableRangeSet<Ljava/lang/Comparable<*>;>;"), annotations: &[] } }, FieldInfo { name: "ranges", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }, FieldInfo { name: "complement", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] } }, FieldInfo { name: "lazyComplement", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x31, signature: Some("<C::Ljava/lang/Comparable;>Lcom/google/common/collect/AbstractRangeSet<TC;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
