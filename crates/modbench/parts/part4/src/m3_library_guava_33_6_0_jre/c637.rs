#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.get_static("com/google/common/collect/RegularImmutableSortedSet", "NATURAL_EMPTY_SET", "Lcom/google/common/collect/RegularImmutableSortedSet;")?.r();
l1a = s0a.take();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
s3a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/RegularImmutableSortedSet", "NATURAL_EMPTY_SET", "Lcom/google/common/collect/RegularImmutableSortedSet;")?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/SortedIterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c986::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
if s0i == 0 { pc = 36; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ImmutableSortedSet"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableSortedSet")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m15, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
s2a = l3a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l2a.clone();
s1i = l1i;
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m13, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = l2a.clone();
s1i = 0i32;
s2i = l1i;
s3a = l0a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0i = 1i32;
l3i = s0i;
s0i = 1i32;
l4i = s0i;
pc = 27; continue 'run;
}
27 => {
s0i = l4i;
s1i = l1i;
if s0i >= s1i { pc = 73; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l2a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l5a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 67; continue 'run;
}
67 => {
l4i = l4i.wrapping_add(1i32);
pc = 27; continue 'run;
}
73 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l1i;
s3a = None;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3i = l3i;
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s2a.clone()), Value::I(s3i)]))?.r();
s3a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c613::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedSet", "comparator", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSetImpl", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s3a = l2a.clone();
s4i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "subSet", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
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
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l3a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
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
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m1"), &[Value::I(s0i)]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
s4i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "subSetImpl", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSetImpl", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m39, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m39, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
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

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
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

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "descendingSet", "Lcom/google/common/collect/ImmutableSortedSet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 24; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "createDescendingSet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/ImmutableSortedSet", "descendingSet", &s1a, Value::R(s2a.clone()))?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedSet", "descendingSet", &s0a, Value::R(s1a.clone()))?;
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedSet$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "size", "()I", &[Value::R(s3a.clone())])?.i();
s3j = s3i as i64;
s4i = 1365i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c634::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/common/collect/ImmutableSortedSet$SerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "toArray", "()[Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c636::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c613::m1, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSet", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSet", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "subSet", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "tailSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSet", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = l2i;
s3a = l3a.clone();
s4i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "subSet", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "descendingSet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSortedSet",
    super_name: "com/google/common/collect/ImmutableSet$CachingAsList",
    interfaces: &["java/util/NavigableSet", "com/google/common/collect/SortedIterable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toImmutableSortedSet", descriptor: "(Ljava/util/Comparator;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;)Ljava/util/stream/Collector<TE;*Lcom/google/common/collect/ImmutableSortedSet<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptySet", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/RegularImmutableSortedSet;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;)Lcom/google/common/collect/RegularImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;TE;TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;Ljava/lang/Comparable;[Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(TE;TE;TE;TE;TE;TE;[TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "([Ljava/lang/Comparable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>([TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Collection;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Comparator;Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Comparator;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Comparator;Ljava/util/Collection;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;Ljava/util/Collection<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOfSorted", descriptor: "(Ljava/util/SortedSet;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/SortedSet<TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "construct", descriptor: "(Ljava/util/Comparator;I[Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x88, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;I[TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderedBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<TE;>;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverseOrder", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<*>;>()Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "naturalOrder", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<*>;>()Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unsafeCompare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unsafeCompare", descriptor: "(Ljava/util/Comparator;Ljava/lang/Object;Ljava/lang/Object;)I", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Comparator<*>;Ljava/lang/Object;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Comparator<-TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "comparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Comparator<-TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;ZTE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TE;ZTE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lower", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceiling", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "higher", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "pollFirst", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TE;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "pollLast", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TE;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "descendingSet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createDescendingSet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Spliterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableSet", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/stream/Collector<TE;*Lcom/google/common/collect/ImmutableSet<TE;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "builderWithExpectedSize", descriptor: "(I)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(I)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;TE;TE;TE;TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E:Ljava/lang/Object;>(TE;TE;TE;TE;TE;TE;[TE;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<Z:Ljava/lang/Object;>([TZ;)Lcom/google/common/collect/ImmutableSortedSet<TZ;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "asList", descriptor: "()Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedSet;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailSet", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headSet", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableSet;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingSet", descriptor: "()Ljava/util/NavigableSet;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(1301)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "comparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x90, signature: Some("Ljava/util/Comparator<-TE;>;"), annotations: &[] } }, FieldInfo { name: "descendingSet", descriptor: "Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, constant: None, meta: Meta { access: 0x80, signature: Some("Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-889275714)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableSet$CachingAsList<TE;>;Ljava/util/NavigableSet<TE;>;Lcom/google/common/collect/SortedIterable<TE;>;"), annotations: &[] },
    record: &[],
};
