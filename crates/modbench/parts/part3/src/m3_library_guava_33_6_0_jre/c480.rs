#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/FluentIterable", "iterableDelegate", &s0a, Value::R(s1a.clone()))?;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Iterable")?;
rt.put_field("com/google/common/collect/FluentIterable", "iterableDelegate", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/google/common/collect/FluentIterable", "iterableDelegate", "Ljava/lang/Iterable;", &s0a)?.r();
if s0a.is_none() { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/FluentIterable", "iterableDelegate", "Ljava/lang/Iterable;", &s0a)?.r();
pc = 15; continue 'run;
}
14 => {
s0a = l0a.clone();
pc = 15; continue 'run;
}
15 => {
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/FluentIterable"));
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/FluentIterable")?;
pc = 23; continue 'run;
}
14 => {
s0a = rt.new_object("com/google/common/collect/FluentIterable$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c476::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/Iterable", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l1a.clone();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m11, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = rt.new_object("com/google/common/collect/FluentIterable$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c477::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 29; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
l3i = l3i.wrapping_add(1i32);
pc = 7; continue 'run;
}
29 => {
s0a = rt.new_object("com/google/common/collect/FluentIterable$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c479::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m10"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m3"), &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m4"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m19"), &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m28"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m29"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m30"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m31"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m34"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m36"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/FluentIterable", "transform", "(Lcom/google/common/base/Function;)Lcom/google/common/collect/FluentIterable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m10, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m1, &[Value::R(s0a.clone())]))?.r();
pc = 34; continue 'run;
}
31 => {
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m0, &[]))?.r();
pc = 34; continue 'run;
}
34 => {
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
let mut l3a: Ref = None;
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i == 0 { pc = 48; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 30; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m0, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = l2a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
48 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 68; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m0, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
68 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/SortedSet"));
if s0i == 0 { pc = 90; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/SortedSet")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/SortedSet", "last", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
90 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 111; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l3a.clone();
s0a = rt.init("com/google/common/base/Optional").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c108::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
111 => {
pc = 90; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m43"), &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m44"), &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = rt.init("com/google/common/collect/FluentIterable").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c559::m14"), &[Value::R(s0a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c911::m1"), &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "immutableSortedCopy", "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c621::m9"), &[Value::R(s0a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c637::m14"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableMultiset").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c597::m10"), &[Value::R(s0a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m33"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Multimaps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c875::m30"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m35"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m13"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 31; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/Collection")?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 67; continue 'run;
}
31 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 38; continue 'run;
}
38 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 38; continue 'run;
}
67 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "join", "(Ljava/lang/Iterable;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c661::m37"), &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Streams").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1046::m0"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/FluentIterable",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Iterable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Iterable<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getDelegate", descriptor: "()Ljava/lang/Iterable;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Ljava/lang/Iterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<TE;>;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>([TE;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lcom/google/common/collect/FluentIterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/FluentIterable<TE;>;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/lang/Iterable<+TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/lang/Iterable<+TT;>;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concatNoDefensiveCopy", descriptor: "([Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8a, signature: Some("<T:Ljava/lang/Object;>([Ljava/lang/Iterable<+TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/FluentIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E:Ljava/lang/Object;>(TE;[TE;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "()Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "append", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "append", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x91, signature: Some("([TE;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Lcom/google/common/base/Predicate;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Lcom/google/common/base/Predicate<-TE;>;)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/lang/Class;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyMatch", descriptor: "(Lcom/google/common/base/Predicate;)Z", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Lcom/google/common/base/Predicate<-TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "allMatch", descriptor: "(Lcom/google/common/base/Predicate;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Lcom/google/common/base/Predicate<-TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "firstMatch", descriptor: "(Lcom/google/common/base/Predicate;)Lcom/google/common/base/Optional;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Lcom/google/common/base/Predicate<-TE;>;)Lcom/google/common/base/Optional<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TE;TT;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "transformAndConcat", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TE;+Ljava/lang/Iterable<+TT;>;>;)Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Lcom/google/common/base/Optional;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/base/Optional<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Lcom/google/common/base/Optional;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/base/Optional<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(I)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(I)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "limit", descriptor: "(I)Lcom/google/common/collect/FluentIterable;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(I)Lcom/google/common/collect/FluentIterable<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toList", descriptor: "()Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toSortedList", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/util/Comparator<-TE;>;)Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toSet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toSortedSet", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/util/Comparator<-TE;>;)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMultiset", descriptor: "()Lcom/google/common/collect/ImmutableMultiset;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMap", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TE;TV;>;)Lcom/google/common/collect/ImmutableMap<TE;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "index", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<K:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TE;TK;>;)Lcom/google/common/collect/ImmutableListMultimap<TK;TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "uniqueIndex", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<K:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TE;TK;>;)Lcom/google/common/collect/ImmutableMap<TK;TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/lang/Class;)[Ljava/lang/Object;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Class<TE;>;)[TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyInto", descriptor: "(Ljava/util/Collection;)Ljava/util/Collection;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("<C::Ljava/util/Collection<-TE;>;>(TC;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Lcom/google/common/base/Joiner;)Ljava/lang/String;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(I)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/stream/Stream<TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "iterableDelegate", descriptor: "Ljava/lang/Iterable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Iterable<TE;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<E:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Iterable<TE;>;"), annotations: &[] },
    record: &[],
};
