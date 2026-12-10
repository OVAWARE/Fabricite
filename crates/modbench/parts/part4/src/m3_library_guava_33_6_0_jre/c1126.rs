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
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c330::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
rt.put_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c330::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("com/google/common/collect/TreeRangeSet$RangesByUpperBound")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s2a)?.r();
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s4a)?.r();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1126::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m5, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s2i)]))?.r();
s3a = l3a.clone();
s4i = l4i;
s4a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s4i)]))?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1126::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1126::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m12, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1126::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "get", "(Ljava/lang/Object;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
if s0a.is_none() { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Cut"));
if s0i == 0 { pc = 75; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = match rt.check_cast(s0a.take(), "com/google/common/collect/Cut") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/NavigableMap", "lowerEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 69; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/common/collect/Range") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/common/collect/Range") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
69 => {
pc = 75; continue 'run;
}
72 => {
l2a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
75 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 72; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 72; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasLowerBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 159; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "lowerEndpoint", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "lowerEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 70; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 159; continue 'run;
}
70 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s1a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "isLessThan", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 128; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = 1i32;
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 159; continue 'run;
}
128 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "lowerEndpoint", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = 1i32;
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 159; continue 'run;
}
159 => {
s0a = rt.new_object("com/google/common/collect/TreeRangeSet$RangesByUpperBound$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1124::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasUpperBound", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "upperEndpoint", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "headMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "descendingMap", "()Ljava/util/NavigableMap;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 59; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "descendingMap", "()Ljava/util/NavigableMap;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 59; continue 'run;
}
59 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m55, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "peek", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s1a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "isLessThan", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 110; continue 'run;
}
110 => {
s0a = rt.new_object("com/google/common/collect/TreeRangeSet$RangesByUpperBound$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1125::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/NavigableMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
23 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "entryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m6, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "rangesByLowerBound", "Ljava/util/NavigableMap;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/NavigableMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
pc = 42; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "entryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = 1i32;
pc = 42; continue 'run;
}
41 => {
s0i = 0i32;
pc = 42; continue 'run;
}
42 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "get", "(Ljava/lang/Object;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "tailMap", "(Lcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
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
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "headMap", "(Lcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s2i = l2i;
s3a = l3a.clone();
s3a = rt.check_cast(s3a.take(), "com/google/common/collect/Cut")?;
s4i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$RangesByUpperBound", "subMap", "(Lcom/google/common/collect/Cut;ZLcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$RangesByUpperBound", "upperBoundWindow", "Lcom/google/common/collect/Range;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/TreeRangeSet$RangesByUpperBound",
    super_name: "com/google/common/collect/AbstractNavigableMap",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/NavigableMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/NavigableMap;Lcom/google/common/collect/Range;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;Lcom/google/common/collect/Range<Lcom/google/common/collect/Cut<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Lcom/google/common/collect/Range;)Ljava/util/NavigableMap;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/Range<Lcom/google/common/collect/Cut<TC;>;>;)Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Lcom/google/common/collect/Cut;ZLcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Cut<TC;>;ZLcom/google/common/collect/Cut<TC;>;Z)Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Lcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Cut<TC;>;Z)Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Lcom/google/common/collect/Cut;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Cut<TC;>;Z)Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Comparator<-Lcom/google/common/collect/Cut<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/Range;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entryIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Iterator<Ljava/util/Map$Entry<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingEntryIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Iterator<Ljava/util/Map$Entry<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/common/collect/TreeRangeSet$RangesByUpperBound;)Lcom/google/common/collect/Range;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "rangesByLowerBound", descriptor: "Ljava/util/NavigableMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/NavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }, FieldInfo { name: "upperBoundWindow", descriptor: "Lcom/google/common/collect/Range;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/Range<Lcom/google/common/collect/Cut<TC;>;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/VisibleForTesting;"],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable<*>;>Lcom/google/common/collect/AbstractNavigableMap<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] },
    record: &[],
};
