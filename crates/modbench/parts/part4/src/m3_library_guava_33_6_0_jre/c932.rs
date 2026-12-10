#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14i: i32 = 0i32;
let mut l15i: i32 = 0i32;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
s0i = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m79"), &[Value::I(s0i), Value::I(s1i)]))?.i();
s0i = l0i;
s1d = f64::from_bits(0x3ff3333333333333);
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m3, &[Value::I(s0i), Value::D(s1d)]))?.i();
l2i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0i = l2i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
l4a = s0a.take();
s0i = l2i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
l5a = s0a.take();
s0i = l0i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l1a.clone();
pc = 45; continue 'run;
}
41 => {
s0i = l0i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
pc = 45; continue 'run;
}
45 => {
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 53; continue 'run;
}
53 => {
s0i = l8i;
s1i = l0i;
if s0i >= s1i { pc = 249; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l1a.clone();
s1i = l8i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l9a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l10a.clone();
s1a = l11a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l10a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
l12i = s0i;
s0a = l11a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
l13i = s0i;
s0i = l12i;
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
s1i = l3i;
s0i = s0i & s1i;
l14i = s0i;
s0i = l13i;
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
s1i = l3i;
s0i = s0i & s1i;
l15i = s0i;
s0a = l4a.clone();
s1i = l14i;
s0a = rt.array_load(&s0a, s1i)?.r();
l16a = s0a.take();
s0a = l5a.clone();
s1i = l15i;
s0a = rt.array_load(&s0a, s1i)?.r();
l17a = s0a.take();
s0a = l10a.clone();
s1a = l11a.clone();
s2a = l16a.clone();
s3i = 1i32;
s0a = match rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = l11a.clone();
s1a = l9a.clone();
s2a = l17a.clone();
match rt.init("com/google/common/collect/RegularImmutableBiMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c932::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 173; continue 'run;
}
165 => {
l18a = s0a.take();
s0i = l0i;
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/JdkBackedImmutableBiMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c681::m0, &[Value::I(s0i), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
173 => {
s0a = l17a.clone();
if s0a.is_some() { pc = 195; continue 'run; }
pc = 178; continue 'run;
}
178 => {
s0a = l16a.clone();
if s0a.is_some() { pc = 195; continue 'run; }
pc = 183; continue 'run;
}
183 => {
s0a = l9a.clone();
s1a = l10a.clone();
s2a = l11a.clone();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
pc = 210; continue 'run;
}
195 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntry$NonTerminalImmutableBiMapEntry")?;
s1a = s0a.clone(); 
s2a = l10a.clone();
s3a = l11a.clone();
s4a = l16a.clone();
s5a = l17a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c571::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
pc = 210; continue 'run;
}
210 => {
l18a = s0a.take();
s0a = l4a.clone();
s1i = l14i;
s2a = l18a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l5a.clone();
s1i = l15i;
s2a = l18a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l6a.clone();
s1i = l8i;
s2a = l18a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0i = l7i;
s1i = l12i;
s2i = l13i;
s1i = s1i ^ s2i;
s0i = s0i.wrapping_add(s1i);
l7i = s0i;
l8i = l8i.wrapping_add(1i32);
pc = 53; continue 'run;
}
249 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableBiMap")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l5a.clone();
s4a = l6a.clone();
s5i = l3i;
s6i = l7i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c932::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/google/common/collect/RegularImmutableMap$BucketOverflowException") { s0a = Some(thrown.0); pc = 165; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c542::m17, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "keyTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "valueTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "mask", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "hashCode", &s0a, Value::I(s1i))?;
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 54; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s1a = Some(rt.intern("value"));
s2a = l1a.clone();
s3a = l2a.clone();
rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m17, &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
l3i = l3i.wrapping_add(1i32);
s0i = l3i;
s1i = 8i32;
if s0i <= s1i { pc = 46; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap$BucketOverflowException")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c934::m0, &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
46 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getNextInValueBucket", "()Lcom/google/common/collect/ImmutableMapEntry;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 2; continue 'run;
}
54 => {
return Ok(Value::Void);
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "keyTable", "[Lcom/google/common/collect/ImmutableMapEntry;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "mask", "I", &s2a)?.i();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableBiMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
pc = 25; continue 'run;
}
13 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntrySet$RegularEntrySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "entries", "[Ljava/util/Map$Entry;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c575::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapKeySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c578::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 54; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4i = l4i.wrapping_add(1i32);
pc = 16; continue 'run;
}
54 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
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
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "hashCode", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableBiMap", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/collect/ImmutableBiMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c542::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "inverse", "Lcom/google/common/collect/ImmutableBiMap;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 37; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/RegularImmutableBiMap$Inverse")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c930::m11, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/RegularImmutableBiMap", "inverse", &s1a, Value::R(s2a.clone()))?;
pc = 38; continue 'run;
}
37 => {
s0a = l1a.clone();
pc = 38; continue 'run;
}
38 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c542::m22, &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableBiMap", "inverse", "()Lcom/google/common/collect/ImmutableBiMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "valueTable", "[Lcom/google/common/collect/ImmutableMapEntry;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "mask", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/RegularImmutableBiMap", "hashCode", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableBiMap")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
s4a = rt.get_static("com/google/common/collect/ImmutableMap", "EMPTY_ENTRY_ARRAY", "[Ljava/util/Map$Entry;")?.r();
s5i = 0i32;
s6i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c932::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/google/common/collect/RegularImmutableBiMap", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularImmutableBiMap",
    super_name: "com/google/common/collect/ImmutableBiMap",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "fromEntries", descriptor: "([Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x88, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntryArray", descriptor: "(I[Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I[Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Lcom/google/common/collect/ImmutableMapEntry;[Lcom/google/common/collect/ImmutableMapEntry;[Ljava/util/Map$Entry;II)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("([Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;[Ljava/util/Map$Entry<TK;TV;>;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkNoConflictInValueBucket", descriptor: "(Ljava/lang/Object;Ljava/util/Map$Entry;Lcom/google/common/collect/ImmutableMapEntry;)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Object;Ljava/util/Map$Entry<**>;Lcom/google/common/collect/ImmutableMapEntry<**>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "createEntrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/BiConsumer;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-TK;-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isHashCodeFast", descriptor: "()Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/ImmutableBiMap;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableBiMap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/BiMap;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/collect/RegularImmutableBiMap;)[Lcom/google/common/collect/ImmutableMapEntry;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "(Lcom/google/common/collect/RegularImmutableBiMap;)I", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Lcom/google/common/collect/RegularImmutableBiMap;)I", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/google/common/collect/RegularImmutableBiMap;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lcom/google/common/collect/RegularImmutableBiMap<Ljava/lang/Object;Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "MAX_LOAD_FACTOR", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3ff3333333333333))), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "keyTable", descriptor: "[Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "valueTable", descriptor: "[Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "entries", descriptor: "[Ljava/util/Map$Entry;", is_static: false, constant: None, meta: Meta { access: 0x90, signature: Some("[Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "mask", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x92, signature: None, annotations: &[] } }, FieldInfo { name: "hashCode", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x92, signature: None, annotations: &[] } }, FieldInfo { name: "inverse", descriptor: "Lcom/google/common/collect/ImmutableBiMap;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableBiMap<TV;TK;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
