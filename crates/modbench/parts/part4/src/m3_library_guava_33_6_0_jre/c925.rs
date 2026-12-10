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
s1a = l2a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m5"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularContiguousSet", "range", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
pc = 40; continue 'run;
}
29 => {
s0a = rt.new_object("com/google/common/collect/EmptyContiguousSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c442::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 40; continue 'run;
}
40 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c925::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = l2i;
if s0i != 0 { pc = 31; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = l4i;
if s0i != 0 { pc = 31; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("com/google/common/collect/EmptyContiguousSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c442::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s2i)]))?.r();
s3a = l3a.clone();
s4i = l4i;
s4a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c357::m3"), &[Value::I(s4i)]))?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c925::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m12, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c925::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0j = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "distance", "(Ljava/lang/Comparable;Ljava/lang/Comparable;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.j();
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/common/collect/RegularContiguousSet$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c921::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/common/collect/RegularContiguousSet$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c922::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 16; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m41, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "leastValueAbove", "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "greatestValueBelow", "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s0i = rt.get_field("com/google/common/collect/DiscreteDomain", "supportsFastOffset", "Z", &s0a)?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("com/google/common/collect/RegularContiguousSet$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c923::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c613::m2, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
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
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s2a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "distance", "(Ljava/lang/Comparable;Ljava/lang/Comparable;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 29; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 2147483647i32;
pc = 33; continue 'run;
}
29 => {
s0j = l1j;
s0i = s0j as i32;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
pc = 33; continue 'run;
}
33 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = match rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Range", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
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

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.init("com/google/common/collect/Collections2").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c384::m5"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/ContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m1"), &[Value::I(s0i)]))?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 28; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
28 => {
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "first", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l2a = s0a.take();
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "last", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i > 0 { pc = 95; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
pc = 106; continue 'run;
}
95 => {
s0a = rt.new_object("com/google/common/collect/EmptyContiguousSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c442::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 106; continue 'run;
}
106 => {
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
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/BoundType", "CLOSED", "Lcom/google/common/collect/BoundType;")?.r();
s2a = rt.get_static("com/google/common/collect/BoundType", "CLOSED", "Lcom/google/common/collect/BoundType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "range", "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/BoundType;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "withLowerBoundType", "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s1a)?.r();
s1a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s2a = l2a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s3a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "withUpperBoundType", "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/RegularContiguousSet"));
if s0i == 0 { pc = 71; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/RegularContiguousSet")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = 1i32;
pc = 70; continue 'run;
}
69 => {
s0i = 0i32;
pc = 70; continue 'run;
}
70 => {
return Ok(Value::I(s0i));
}
71 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m36, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularContiguousSet$SerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularContiguousSet", "range", "Lcom/google/common/collect/Range;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s3a)?.r();
s4a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c924::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "last", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "tailSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "subSetImpl", "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "headSetImpl", "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/RegularContiguousSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c925::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularContiguousSet",
    super_name: "com/google/common/collect/ContiguousSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/Range;Lcom/google/common/collect/DiscreteDomain;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/Range<TC;>;Lcom/google/common/collect/DiscreteDomain<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "intersectionInCurrentDomain", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Comparable;ZLjava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;ZTC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Comparable;Z)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;Z)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equalsOrThrow", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Z", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Comparable<*>;Ljava/lang/Comparable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAsList", descriptor: "()Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableList<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "intersection", descriptor: "(Lcom/google/common/collect/ContiguousSet;)Lcom/google/common/collect/ContiguousSet;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/ContiguousSet<TC;>;)Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "range", descriptor: "()Lcom/google/common/collect/Range;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "range", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/BoundType;)Lcom/google/common/collect/Range;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/BoundType;)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Z", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "range", descriptor: "Lcom/google/common/collect/Range;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/Range<TC;>;"), annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable;>Lcom/google/common/collect/ContiguousSet<TC;>;"), annotations: &[] },
    record: &[],
};
