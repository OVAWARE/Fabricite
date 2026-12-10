#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/NaturalOrdering", "INSTANCE", "Lcom/google/common/collect/NaturalOrdering;")?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Ordering"));
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Ordering")?;
pc = 22; continue 'run;
}
14 => {
s0a = rt.new_object("com/google/common/collect/ComparatorOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c402::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.new_object("com/google/common/collect/ReverseOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c950::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/NullsFirstOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c905::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/NullsLastOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c906::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ByFunctionOrdering")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c358::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/util/Map$Entry", name: "getKey", descriptor: "()Ljava/lang/Object;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "onResultOf", "(Lcom/google/common/base/Function;)Lcom/google/common/collect/Ordering;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/CompoundOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s3a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s3a.clone())]))?.r();
s3a = rt.check_cast(s3a.take(), "java/util/Comparator")?;
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c407::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/LexicographicalOrdering")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c685::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
31 => {
s0a = l2a.clone();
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/util/Iterator;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i > 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
pc = 14; continue 'run;
}
13 => {
s0a = l2a.clone();
pc = 14; continue 'run;
}
14 => {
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 25; continue 'run;
}
25 => {
s0i = l8i;
s1i = l7i;
if s0i >= s1i { pc = 55; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l6a.clone();
s1i = l8i;
s0a = rt.array_load(&s0a, s1i)?.r();
l9a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "min", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
l8i = l8i.wrapping_add(1i32);
pc = 25; continue 'run;
}
55 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
31 => {
s0a = l2a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/util/Iterator;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i < 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
pc = 14; continue 'run;
}
13 => {
s0a = l2a.clone();
pc = 14; continue 'run;
}
14 => {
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 25; continue 'run;
}
25 => {
s0i = l8i;
s1i = l7i;
if s0i >= s1i { pc = 55; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l6a.clone();
s1i = l8i;
s0a = rt.array_load(&s0a, s1i)?.r();
l9a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "max", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
l8i = l8i.wrapping_add(1i32);
pc = 25; continue 'run;
}
55 => {
s0a = l5a.clone();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 67; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0j = s0i as i64;
s1j = 2i64;
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_mul(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 67; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l0a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l2i;
if s0i <= s1i { pc = 58; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l4a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
pc = 58; continue 'run;
}
58 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
67 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "leastOf", "(Ljava/util/Iterator;I)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0i = l2i;
s1a = Some(rt.intern("k"));
s0i = rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m1"), &[Value::I(s0i), Value::R(s1a.clone())]))?.i();
s0i = l2i;
if s0i == 0 { pc = 25; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 29; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0i = l2i;
s1i = 1073741823i32;
if s0i < s1i { pc = 76; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/Lists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c722::m4, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l2i;
if s0i <= s1i { pc = 67; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "subList", "(II)Ljava/util/List;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 67; continue 'run;
}
67 => {
s0a = l3a.clone();
rt.invoke(Call::Virtual, "java/util/ArrayList", "trimToSize", "()V", &[Value::R(s0a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
76 => {
s0i = l2i;
s1a = l0a.clone();
s0a = rt.init("com/google/common/collect/TopKSelector").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1088::m1, &[Value::I(s0i), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/TopKSelector", "offerAll", "(Ljava/util/Iterator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TopKSelector", "topK", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "reverse", "()Lcom/google/common/collect/Ordering;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "leastOf", "(Ljava/lang/Iterable;I)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "reverse", "()Lcom/google/common/collect/Ordering;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "leastOf", "(Ljava/util/Iterator;I)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m15, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i <= 0 { pc = 52; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
52 => {
s0a = l4a.clone();
l3a = s0a.take();
pc = 23; continue 'run;
}
58 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i < 0 { pc = 52; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
52 => {
s0a = l4a.clone();
l3a = s0a.take();
pc = 23; continue 'run;
}
58 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Ordering",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "natural", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<C::Ljava/lang/Comparable;>()Lcom/google/common/collect/Ordering<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/Ordering;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Comparator<TT;>;)Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lcom/google/common/collect/Ordering;)Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/collect/Ordering<TT;>;)Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "explicit", descriptor: "(Ljava/util/List;)Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;)Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "explicit", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>(TT;[TT;)Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allEqual", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/Ordering<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "usingToString", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/Ordering<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "arbitrary", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/Ordering<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:TT;>()Lcom/google/common/collect/Ordering<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullsFirst", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:TT;>()Lcom/google/common/collect/Ordering<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullsLast", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:TT;>()Lcom/google/common/collect/Ordering<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "onResultOf", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<F:Ljava/lang/Object;>(Lcom/google/common/base/Function<TF;+TT;>;)Lcom/google/common/collect/Ordering<TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "onKeys", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("<T2:TT;>()Lcom/google/common/collect/Ordering<Ljava/util/Map$Entry<TT2;*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compound", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:TT;>(Ljava/util/Comparator<-TU;>;)Lcom/google/common/collect/Ordering<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compound", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/Ordering;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/util/Comparator<-TT;>;>;)Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lexicographical", descriptor: "()Lcom/google/common/collect/Ordering;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:TT;>()Lcom/google/common/collect/Ordering<Ljava/lang/Iterable<TS;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;TT;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Ljava/util/Iterator;)Ljava/lang/Object;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/util/Iterator<TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Object;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(TE;TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: Some("<E:TT;>(TE;TE;TE;[TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Ljava/util/Iterator;)Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/util/Iterator<TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Object;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(TE;TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: Some("<E:TT;>(TE;TE;TE;[TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "leastOf", descriptor: "(Ljava/lang/Iterable;I)Ljava/util/List;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;I)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "leastOf", descriptor: "(Ljava/util/Iterator;I)Ljava/util/List;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/util/Iterator<TE;>;I)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatestOf", descriptor: "(Ljava/lang/Iterable;I)Ljava/util/List;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;I)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatestOf", descriptor: "(Ljava/util/Iterator;I)Ljava/util/List;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/util/Iterator<TE;>;I)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sortedCopy", descriptor: "(Ljava/lang/Iterable;)Ljava/util/List;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immutableSortedCopy", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:TT;>(Ljava/lang/Iterable<TE;>;)Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isOrdered", descriptor: "(Ljava/lang/Iterable;)Z", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isStrictlyOrdered", descriptor: "(Ljava/lang/Iterable;)Z", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "(Ljava/util/List;Ljava/lang/Object;)I", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<+TT;>;TT;)I"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
    ],
    fields: &[FieldInfo { name: "LEFT_IS_GREATER", descriptor: "I", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "RIGHT_IS_GREATER", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Comparator<TT;>;"), annotations: &[] },
    record: &[],
};
