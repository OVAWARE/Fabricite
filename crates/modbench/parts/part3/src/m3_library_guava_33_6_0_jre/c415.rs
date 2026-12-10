#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
l2a = s0a.take();
s0a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasLowerBound", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = match rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "minValue", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c918::m11"), &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasUpperBound", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 50; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = match rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "maxValue", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c918::m8"), &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
pc = 50; continue 'run;
}
50 => {
pc = 63; continue 'run;
}
53 => {
l3a = s0a.take();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
63 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 75; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = 1i32;
l3i = s0i;
pc = 123; continue 'run;
}
75 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "leastValueAbove", "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "greatestValueBelow", "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
s0i = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c918::m41"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i <= 0 { pc = 121; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0i = 1i32;
pc = 122; continue 'run;
}
121 => {
s0i = 0i32;
pc = 122; continue 'run;
}
122 => {
l3i = s0i;
pc = 123; continue 'run;
}
123 => {
s0i = l3i;
if s0i == 0 { pc = 138; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = rt.new_object("com/google/common/collect/EmptyContiguousSet")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c442::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 147; continue 'run;
}
138 => {
s0a = rt.new_object("com/google/common/collect/RegularContiguousSet")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c925::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 147; continue 'run;
}
147 => {
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/NoSuchElementException") { s0a = Some(thrown.0); pc = 53; continue 'run; } return Err(thrown); }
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
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c911::m0"), &[]))?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c637::m23"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ContiguousSet", "domain", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l2a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i > 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
pc = 29; continue 'run;
}
28 => {
s0i = 0i32;
pc = 29; continue 'run;
}
29 => {
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m1, &[Value::I(s0i)]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s3a = l2a.clone();
s4i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSetImpl", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l3a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i > 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
pc = 29; continue 'run;
}
28 => {
s0i = 0i32;
pc = 29; continue 'run;
}
29 => {
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m1, &[Value::I(s0i)]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
s4i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSetImpl", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c432::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "range", "()Lcom/google/common/collect/Range;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSet", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSet", "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSet", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSet", "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSet", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSet", "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSet", "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSet", "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSet", "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "tailSet", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "headSet", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "subSet", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ContiguousSet",
    super_name: "com/google/common/collect/ImmutableSortedSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Lcom/google/common/collect/Range;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/ContiguousSet;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable;>(Lcom/google/common/collect/Range<TC;>;Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "closed", descriptor: "(II)Lcom/google/common/collect/ContiguousSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/google/common/collect/ContiguousSet<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "closed", descriptor: "(JJ)Lcom/google/common/collect/ContiguousSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(JJ)Lcom/google/common/collect/ContiguousSet<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "closedOpen", descriptor: "(II)Lcom/google/common/collect/ContiguousSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(II)Lcom/google/common/collect/ContiguousSet<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "closedOpen", descriptor: "(JJ)Lcom/google/common/collect/ContiguousSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(JJ)Lcom/google/common/collect/ContiguousSet<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;TC;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;ZTC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TC;ZTC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersection", descriptor: "(Lcom/google/common/collect/ContiguousSet;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/ContiguousSet<TC;>;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "range", descriptor: "()Lcom/google/common/collect/Range;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "range", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/BoundType;)Lcom/google/common/collect/Range;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/BoundType;)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createDescendingSet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "domain", descriptor: "Lcom/google/common/collect/DiscreteDomain;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/collect/DiscreteDomain<TC;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<C::Ljava/lang/Comparable;>Lcom/google/common/collect/ImmutableSortedSet<TC;>;"), annotations: &[] },
    record: &[],
};
