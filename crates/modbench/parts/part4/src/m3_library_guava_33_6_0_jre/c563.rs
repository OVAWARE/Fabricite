#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 4i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m1, &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
s1a = rt.new_ref_array("java/util/Map$Entry", s1i)?;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entriesUsed", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 37; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s2a)?.r();
s2i = rt.array_length(&s2a)?;
s3i = l1i;
s2i = rt.init("com/google/common/collect/ImmutableCollection$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m0, &[Value::I(s2i), Value::I(s3i)]))?.i();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/util/Map$Entry;")?;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entriesUsed", &s0a, Value::I(s1i))?;
pc = 37; continue 'run;
}
37 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "size", &s2a, Value::I(s3i))?;
s2a = l3a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "putAll", "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s1a)?.i();
s2a = l1a.clone();
s2a = rt.check_cast(s2a.take(), "java/util/Collection")?;
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 32; continue 'run;
}
60 => {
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s3a)?.i();
s4a = l1a.clone();
s4i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s4a)?.i();
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s1a)?.i();
s2a = l1a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s0a)?.i();
pc = match s0i { 0i32 => 32, 1i32 => 36, _ => 65 }; continue 'run;
}
32 => {
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
65 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "valueComparator", "Ljava/util/Comparator;", &s0a)?.r();
if s0a.is_some() { pc = 85; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
l2a = s0a.take();
pc = 169; continue 'run;
}
85 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entriesUsed", "Z", &s0a)?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s2a)?.i();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/util/Map$Entry;")?;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entries", &s0a, Value::R(s1a.clone()))?;
pc = 110; continue 'run;
}
110 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
l4a = s0a.take();
s0i = l1i;
if s0i != 0 { pc = 144; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "size", "I", &s1a)?.i();
s0a = rt.init("com/google/common/collect/ImmutableMap$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m14, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 144; continue 'run; }
pc = 136; continue 'run;
}
136 => {
s0a = l5a.clone();
l4a = s0a.take();
s0a = l5a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
pc = 144; continue 'run;
}
144 => {
s0a = l4a.clone();
s1i = 0i32;
s2i = l3i;
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableMap$Builder", "valueComparator", "Ljava/util/Comparator;", &s3a)?.r();
s3a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m1, &[Value::R(s3a.clone())]))?.r();
s4a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/util/Map$Entry", name: "getValue", descriptor: "()Ljava/lang/Object;" }, vec![]);
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "onResultOf", "(Lcom/google/common/base/Function;)Lcom/google/common/collect/Ordering;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l4a.clone();
l2a = s0a.take();
pc = 169; continue 'run;
}
169 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/ImmutableMap$Builder", "entriesUsed", &s0a, Value::I(s1i))?;
s0i = l3i;
s1a = l2a.clone();
s2i = l1i;
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m1, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m9, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m9, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = rt.new_object("java/util/BitSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/BitSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
pc = 21; continue 'run;
}
21 => {
s0i = l4i;
if s0i < 0 { pc = 56; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 50; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l3a.clone();
s1i = l4i;
rt.invoke(Call::Virtual, "java/util/BitSet", "set", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 50; continue 'run;
}
50 => {
l4i = l4i.wrapping_add(-1i32);
pc = 21; continue 'run;
}
56 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/BitSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
65 => {
s0i = l1i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/BitSet", "cardinality", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_sub(s1i);
s0a = rt.new_ref_array("java/util/Map$Entry", s0i)?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 82; continue 'run;
}
82 => {
s0i = l5i;
s1i = l1i;
if s0i >= s1i { pc = 115; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l3a.clone();
s1i = l5i;
s0i = rt.invoke(Call::Virtual, "java/util/BitSet", "get", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 109; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = l4a.clone();
s1i = l6i;
l6i = l6i.wrapping_add(1i32);
s2a = l0a.clone();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 109; continue 'run;
}
109 => {
l5i = l5i.wrapping_add(1i32);
pc = 82; continue 'run;
}
115 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableMap$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "(I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<+TK;+TV;>;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderEntriesByValue", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;)Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Z)Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Z)Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildOrThrow", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildKeepingLast", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildJdkBacked", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastEntryForEachKey", descriptor: "([Ljava/util/Map$Entry;I)[Ljava/util/Map$Entry;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<TK;TV;>;I)[Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "valueComparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Comparator<-TV;>;"), annotations: &[] } }, FieldInfo { name: "entries", descriptor: "[Ljava/util/Map$Entry;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("[Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "entriesUsed", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;"],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[] }] },
    record: &[],
};
