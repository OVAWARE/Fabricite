#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m5, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s2a.clone())]))?.r();
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m29, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/ImmutableSortedMap", "NATURAL_EMPTY_MAP", "Lcom/google/common/collect/ImmutableSortedMap;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s3a = s2a.clone(); 
s4a = l1a.clone();
s4a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m2, &[Value::R(s4a.clone())]))?.r();
s5a = l0a.clone();
s5a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s5a.clone())]))?.r();
s5a = rt.check_cast(s5a.take(), "java/util/Comparator")?;
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s3a = l2a.clone();
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m2, &[Value::R(s3a.clone())]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m29, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l3i;
pc = match s0i { 0i32 => 28, 1i32 => 33, _ => 63 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l2a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
63 => {
s0i = l3i;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l5a = s0a.take();
s0i = l3i;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l6a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 148; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0i = 0i32;
l7i = s0i;
pc = 82; continue 'run;
}
82 => {
s0i = l7i;
s1i = l3i;
if s0i >= s1i { pc = 145; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l2a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l8a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
s0a = l9a.clone();
s1a = l10a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l5a.clone();
s1i = l7i;
s2a = l9a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l6a.clone();
s1i = l7i;
s2a = l10a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l7i = l7i.wrapping_add(1i32);
pc = 82; continue 'run;
}
145 => {
pc = 319; continue 'run;
}
148 => {
s0a = l2a.clone();
s1i = 0i32;
s2i = l3i;
s3a = l0a.clone();
s3a = rt.make_lambda("java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", Target::Mod { code: crate::m3_library_guava_33_6_0_jre::c630::m100, descriptor: "(Ljava/util/Comparator;Ljava/util/Map$Entry;Ljava/util/Map$Entry;)I", is_static: true }, vec![Value::R(s3a.clone())]);
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l5a.clone();
s1i = 0i32;
s2a = l8a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l6a.clone();
s1i = 0i32;
s2a = l7a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l5a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l6a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0i = 1i32;
l9i = s0i;
pc = 211; continue 'run;
}
211 => {
s0i = l9i;
s1i = l3i;
if s0i >= s1i { pc = 319; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0a = l2a.clone();
s1i = l9i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l10a = s0a.take();
s0a = l2a.clone();
s1i = l9i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l11a = s0a.take();
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
s0a = l12a.clone();
s1a = l13a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l5a.clone();
s1i = l9i;
s2a = l12a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l6a.clone();
s1i = l9i;
s2a = l13a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = l8a.clone();
s2a = l12a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 299; continue 'run; }
pc = 295; continue 'run;
}
295 => {
s0i = 1i32;
pc = 300; continue 'run;
}
299 => {
s0i = 0i32;
pc = 300; continue 'run;
}
300 => {
s1a = Some(rt.intern("key"));
s2a = l10a.clone();
s3a = l11a.clone();
rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m17, &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
s0a = l12a.clone();
l8a = s0a.take();
l9i = l9i.wrapping_add(1i32);
pc = 211; continue 'run;
}
319 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s3a = s2a.clone(); 
s4a = rt.new_object("com/google/common/collect/RegularImmutableList")?;
s5a = s4a.clone(); 
s6a = l5a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c933::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s5a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s3a = rt.new_object("com/google/common/collect/RegularImmutableList")?;
s4a = s3a.clone(); 
s5a = l6a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c933::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m29, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = l2a.clone();
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m30, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m21, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedMap", "keySet", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedMap", "valueList", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedMap", "descendingMap", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "asList", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 48; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s3i = l3i;
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
rt.invoke(Call::Interface, "java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 15; continue 'run;
}
48 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "indexOf", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
pc = 26; continue 'run;
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 1i32;
pc = 25; continue 'run;
}
24 => {
s0i = 0i32;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m40, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
pc = 21; continue 'run;
}
13 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap$1EntrySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c627::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 21; continue 'run;
}
21 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should never be called"));
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should never be called"));
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "keySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "keySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "first", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "keySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "last", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0i = l1i;
s1i = l2i;
if s0i != s1i { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s2a)?.r();
s3i = l1i;
s4i = l2i;
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "getSubSet", "(II)Lcom/google/common/collect/RegularImmutableSortedSet;", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
s4i = l1i;
s5i = l2i;
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "subList", "(II)Lcom/google/common/collect/ImmutableList;", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m29, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s2a)?.r();
s3a = l1a.clone();
s3a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s3a.clone())]))?.r();
s4i = l2i;
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "headIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?.i();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m44, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "subMap", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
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
s1a = Some(rt.intern("expected fromKey <= toKey but %s > %s"));
s2a = l1a.clone();
s3a = l3a.clone();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m23"), &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
s0a = l0a.clone();
s1a = l3a.clone();
s2i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s1a)?.r();
s2a = l1a.clone();
s2a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s2a.clone())]))?.r();
s3i = l2i;
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "tailIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "size", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m44, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "lastEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "lowerEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m85, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "lastEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "floorEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m85, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "firstEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "ceilingEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m85, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "firstEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "higherEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m85, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
pc = 25; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "entrySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "asList", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
pc = 30; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "entrySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet", "asList", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
pc = 30; continue 'run;
}
30 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "descendingMap", "Lcom/google/common/collect/ImmutableSortedMap;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 56; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 30; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "reverse", "()Lcom/google/common/collect/Ordering;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "descendingSet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/google/common/collect/RegularImmutableSortedSet")?;
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
s3a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "reverse", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m30, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
56 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "descendingSet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap$SerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c629::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "keySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "entrySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "values", "()Lcom/google/common/collect/ImmutableCollection;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "keySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "subMap", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "tailMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "headMap", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "subMap", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "descendingKeySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "navigableKeySet", "()Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap", "descendingMap", "()Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m96(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m97(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s3i = l3i;
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m25, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "keySet", "Lcom/google/common/collect/RegularImmutableSortedSet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap", "valueList", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
rt.put_static("com/google/common/collect/ImmutableSortedMap", "NATURAL_ORDER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/collect/ImmutableSortedMap")?;
s1a = s0a.clone(); 
s2a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
s2a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s2a.clone())]))?.r();
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m29, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("com/google/common/collect/ImmutableSortedMap", "NATURAL_EMPTY_MAP", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSortedMap",
    super_name: "com/google/common/collect/ImmutableMap",
    interfaces: &["java/util/NavigableMap"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toImmutableSortedMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableSortedMap", descriptor: "(Ljava/util/Comparator;Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableSortedMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;Ljava/util/function/BinaryOperator<TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableSortedMap", descriptor: "(Ljava/util/Comparator;Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;Ljava/util/function/BinaryOperator<TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyMap", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/util/Comparator;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;Ljava/lang/Comparable;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Map;Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<+TK;+TV;>;Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOfSorted", descriptor: "(Ljava/util/SortedMap;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/SortedMap<TK;+TV;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOfInternal", descriptor: "(Ljava/util/Map;Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<+TK;+TV;>;Ljava/util/Comparator<-TK;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntries", descriptor: "([Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: Some("<K::Ljava/lang/Comparable<-TK;>;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntries", descriptor: "(Ljava/util/Comparator;ZLjava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;ZLjava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntries", descriptor: "(Ljava/util/Comparator;Z[Ljava/util/Map$Entry;I)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<-TK;>;Z[Ljava/util/Map$Entry<TK;TV;>;I)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "naturalOrder", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<*>;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderedBy", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Comparator<TK;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverseOrder", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<*>;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/RegularImmutableSortedSet;Lcom/google/common/collect/ImmutableList;)V", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/RegularImmutableSortedSet<TK;>;Lcom/google/common/collect/ImmutableList<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/RegularImmutableSortedSet;Lcom/google/common/collect/ImmutableList;Lcom/google/common/collect/ImmutableSortedMap;)V", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/RegularImmutableSortedSet<TK;>;Lcom/google/common/collect/ImmutableList<TV;>;Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/BiConsumer;)V", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-TK;-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createEntrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Comparator<-TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "firstKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSubMap", descriptor: "(II)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(II)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Z)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TK;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;ZTK;Z)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Z)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lowerEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lowerKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "floorEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floorKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceilingEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceilingKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "higherEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "higherKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "firstEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pollFirstEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "pollLastEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "descendingMap", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "navigableKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableMap<TK;TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toImmutableMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;Ljava/util/function/BinaryOperator<TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableMap<TK;TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "builderWithExpectedSize", descriptor: "(I)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "ofEntries", descriptor: "([Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }, Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingKeySet", descriptor: "()Ljava/util/NavigableSet;", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "navigableKeySet", descriptor: "()Ljava/util/NavigableSet;", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingMap", descriptor: "()Ljava/util/NavigableMap;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/util/Comparator;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Ljava/util/Comparator;Z[Ljava/util/Map$Entry;I)Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "(Lcom/google/common/collect/ImmutableSortedMap;)Lcom/google/common/collect/RegularImmutableSortedSet;", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Lcom/google/common/collect/ImmutableSortedMap;)Lcom/google/common/collect/ImmutableList;", is_static: true, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fromEntries$0", descriptor: "(Ljava/util/Comparator;Ljava/util/Map$Entry;Ljava/util/Map$Entry;)I", is_static: true, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NATURAL_ORDER", descriptor: "Ljava/util/Comparator;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Comparator<*>;"), annotations: &[] } }, FieldInfo { name: "NATURAL_EMPTY_MAP", descriptor: "Lcom/google/common/collect/ImmutableSortedMap;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/common/collect/ImmutableSortedMap<Ljava/lang/Comparable<*>;Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "keySet", descriptor: "Lcom/google/common/collect/RegularImmutableSortedSet;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/RegularImmutableSortedSet<TK;>;"), annotations: &[] } }, FieldInfo { name: "valueList", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableList<TV;>;"), annotations: &[] } }, FieldInfo { name: "descendingMap", descriptor: "Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMap<TK;TV;>;Ljava/util/NavigableMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
