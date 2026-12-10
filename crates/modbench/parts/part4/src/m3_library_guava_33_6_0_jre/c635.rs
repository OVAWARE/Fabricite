#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2i = 4i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c635::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c612::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Comparator")?;
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s2a)?.r();
s2i = rt.array_length(&s2a)?;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s0a)?.i();
if s0i != 0 { pc = 8; continue 'run; }
pc = 7; continue 'run;
}
7 => {
return Ok(Value::Void);
}
8 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s2a)?.i();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0i = 1i32;
l1i = s0i;
s0i = 1i32;
l2i = s0i;
pc = 28; continue 'run;
}
28 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s1a)?.i();
if s0i >= s1i { pc = 127; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l1i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i >= 0 { pc = 82; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l1i;
l1i = l1i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 121; continue 'run;
}
82 => {
s0i = l3i;
if s0i <= 0 { pc = 121; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Comparator "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" compare method violates its contract"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
121 => {
l2i = l2i.wrapping_add(1i32);
pc = 28; continue 'run;
}
127 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s2a)?.i();
s3a = None;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "copyIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 60; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c635::m3, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.init("com/google/common/collect/ImmutableCollection$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m0, &[Value::I(s0i), Value::I(s1i)]))?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 60; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", &s0a, Value::R(s1a.clone()))?;
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m12, &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 38; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4i = l4i.wrapping_add(1i32);
pc = 13; continue 'run;
}
38 => {
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c612::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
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
let mut l3i: i32 = 0i32;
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
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "copyIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableSortedSet$Builder")?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 11; continue 'run;
}
11 => {
s0i = l3i;
s1a = l2a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s1a)?.i();
if s0i >= s1i { pc = 36; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 11; continue 'run;
}
36 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c635::m3, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s0a)?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/ImmutableSortedSet$Builder", "forceCopy", &s0a, Value::I(s1i))?;
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "elements", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "n", "I", &s3a)?.i();
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s2a.clone()), Value::I(s3i)]))?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSortedSet$Builder", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "build", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "combine", "(Lcom/google/common/collect/ImmutableSet$Builder;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "addAll", "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSortedSet$Builder",
    super_name: "com/google/common/collect/ImmutableSet$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Comparator<-TE;>;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sortAndDedup", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: Some("([TE;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableSet$Builder;)Lcom/google/common/collect/ImmutableSortedSet$Builder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableSet$Builder<TE;>;)Lcom/google/common/collect/ImmutableSortedSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableSet$Builder;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "comparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Comparator<-TE;>;"), annotations: &[] } }, FieldInfo { name: "elements", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("[TE;"), annotations: &[] } }, FieldInfo { name: "n", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] },
    record: &[],
};
