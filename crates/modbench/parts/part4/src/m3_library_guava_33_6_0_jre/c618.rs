#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c620::m0, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", &s0a, Value::I(s1i))?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c620::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s1a)?.r();
if s1a.is_some() { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s1a = None;
pc = 27; continue 'run;
}
17 => {
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
pc = 27; continue 'run;
}
27 => {
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", "I", &s1a)?.i();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", "I", &s1a)?.i();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashCode", "I", &s1a)?.i();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashCode", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 62; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s0a)?.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "addDedupedElement", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "ensureTableCapacity", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l3i;
l5i = s0i;
pc = 30; continue 'run;
}
30 => {
s0i = l5i;
s1i = l3i;
s0i = s0i.wrapping_sub(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", "I", &s1a)?.i();
if s0i >= s1i { pc = 112; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = l5i;
s1i = l4i;
s0i = s0i & s1i;
l6i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 95; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "addDedupedElement", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l6i;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashCode", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashCode", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "ensureTableCapacity", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
95 => {
s0a = l7a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 106; continue 'run; }
pc = 104; continue 'run;
}
104 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
106 => {
l5i = l5i.wrapping_add(1i32);
pc = 30; continue 'run;
}
112 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c617::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s0a)?.i();
s0i = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m22, &[Value::I(s0i)]))?.i();
l1i = s0i;
s0i = l1i;
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 63; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s3a)?.i();
s1a = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m7, &[Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i)]))?.r();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l1i;
s1i = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m10, &[Value::I(s1i)]))?.i();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x3fe6666666666666);
s2i = l1i;
s2d = s2i as f64;
s1d = s1d * s2d;
s1i = s1d as i32;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", &s0a, Value::I(s1i))?;
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s0i = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m9, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 84; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c617::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 85; continue 'run;
}
84 => {
s0a = l0a.clone();
pc = 85; continue 'run;
}
85 => {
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s0a)?.i();
pc = match s0i { 0i32 => 32, 1i32 => 36, _ => 49 }; continue 'run;
}
32 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
49 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 68; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s0a)?.r();
pc = 79; continue 'run;
}
68 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s1a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 79; continue 'run;
}
79 => {
l1a = s0a.take();
s0a = rt.new_object("com/google/common/collect/RegularImmutableSet")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashCode", "I", &s3a)?.i();
s4a = l0a.clone();
s4a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s4a)?.r();
s4a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "[Ljava/lang/Object;")?;
s5a = l0a.clone();
s5a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s5a)?.r();
s5i = rt.array_length(&s5a)?;
s6i = 1i32;
s5i = s5i.wrapping_sub(s6i);
rt.enter(crate::m3_library_guava_33_6_0_jre::c942::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l5i;
s1i = l2i;
if s0i >= s1i { pc = 78; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
l7i = s0i;
s0i = l7i;
l8i = s0i;
pc = 43; continue 'run;
}
43 => {
s0i = l8i;
s1i = l4i;
s0i = s0i & s1i;
l9i = s0i;
s0a = l3a.clone();
s1i = l9i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 66; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l3a.clone();
s1i = l9i;
s2a = l6a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 72; continue 'run;
}
66 => {
l8i = l8i.wrapping_add(1i32);
pc = 43; continue 'run;
}
72 => {
l5i = l5i.wrapping_add(1i32);
pc = 14; continue 'run;
}
78 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l1i;
s0i = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m22, &[Value::I(s0i)]))?.i();
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", &s0a, Value::R(s1a.clone()))?;
pc = 69; continue 'run;
}
23 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", "I", &s1a)?.i();
if s0i <= s1i { pc = 68; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s1i = 1073741824i32;
if s0i >= s1i { pc = 68; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", "[Ljava/lang/Object;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "distinct", "I", &s3a)?.i();
s1a = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m7, &[Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i)]))?.r();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "hashTable", &s0a, Value::R(s1a.clone()))?;
pc = 69; continue 'run;
}
68 => {
return Ok(Value::Void);
}
69 => {
s0a = l0a.clone();
s1i = l2i;
s1i = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m10, &[Value::I(s1i)]))?.i();
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "maxRunBeforeFallback", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x3fe6666666666666);
s2i = l2i;
s2d = s2i as f64;
s1d = s1d * s2d;
s1i = s1d as i32;
rt.put_field("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl", "expandTableThreshold", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s0i = rt.init("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m10, &[Value::I(s0i)]))?.i();
l1i = s0i;
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0i = 0i32;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 106; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = l3i;
s1i = l4i;
if s0i != s1i { pc = 62; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 62; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = l3i;
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = l2i;
s1i = s1i & s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = l3i;
s1i = l1i;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
pc = 56; continue 'run;
}
53 => {
l3i = l3i.wrapping_add(1i32);
pc = 56; continue 'run;
}
56 => {
s0i = l3i;
l4i = s0i;
pc = 16; continue 'run;
}
62 => {
s0i = l3i;
s1i = l1i;
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
pc = 69; continue 'run;
}
69 => {
s0i = l5i;
s1i = l4i;
if s0i < s1i { pc = 104; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l0a.clone();
s1i = l5i;
s2i = l2i;
s1i = s1i & s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 98; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0i = l3i;
s1i = l1i;
s0i = s0i.wrapping_add(s1i);
l4i = s0i;
s0i = l5i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
pc = 16; continue 'run;
}
98 => {
l5i = l5i.wrapping_add(-1i32);
pc = 69; continue 'run;
}
104 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
106 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 13i32;
s1i = l0i;
s2a = rt.get_static("java/math/RoundingMode", "UNNECESSARY", "Ljava/math/RoundingMode;")?.r();
s1i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1500::m4, &[Value::I(s1i), Value::R(s2a.clone())]))?.i();
s0i = s0i.wrapping_mul(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSet$RegularSetBuilderImpl",
    super_name: "com/google/common/collect/ImmutableSet$SetBuilderImpl",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableSet$RegularSetBuilderImpl;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableSet$RegularSetBuilderImpl<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "insertInHashTable", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "review", descriptor: "()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "rebuildHashTable", descriptor: "(I[Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureTableCapacity", descriptor: "(I)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashFloodingDetected", descriptor: "([Ljava/lang/Object;)Z", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxRunBeforeFallback", descriptor: "(I)I", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "hashTable", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "maxRunBeforeFallback", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "expandTableThreshold", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "hashCode", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_RUN_MULTIPLIER", descriptor: "I", is_static: true, constant: Some(Constant::Int(13)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] },
    record: &[],
};
