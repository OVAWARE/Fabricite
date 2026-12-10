#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l0a.clone();
s2i = 1i32;
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m1, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
s0i = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m79"), &[Value::I(s0i), Value::I(s1i)]))?.i();
s0i = l0i;
if s0i != 0 { pc = 17; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.get_static("com/google/common/collect/RegularImmutableMap", "EMPTY", "Lcom/google/common/collect/ImmutableMap;")?.r();
l3a = s0a.take();
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0i = l0i;
s1a = l1a.clone();
s2i = l2i;
s0a = match rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m2, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
24 => {
l3a = s0a.take();
s0i = l0i;
s1a = l1a.clone();
s2i = l2i;
s0a = rt.init("com/google/common/collect/JdkBackedImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c682::m0, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/google/common/collect/RegularImmutableMap$BucketOverflowException") { s0a = Some(thrown.0); pc = 24; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13i: i32 = 0i32;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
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
let mut s4i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 10; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l1a.clone();
pc = 14; continue 'run;
}
10 => {
s0i = l0i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
pc = 14; continue 'run;
}
14 => {
l3a = s0a.take();
s0i = l0i;
s1d = f64::from_bits(0x3ff3333333333333);
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m3, &[Value::I(s0i), Value::D(s1d)]))?.i();
l4i = s0i;
s0i = l4i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
l5a = s0a.take();
s0i = l4i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l6i = s0i;
s0a = None;
l7a = s0a.take();
s0i = 0i32;
l8i = s0i;
s0i = l0i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l9i = s0i;
pc = 48; continue 'run;
}
48 => {
s0i = l9i;
if s0i < 0 { pc = 227; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l1a.clone();
s1i = l9i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l10a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = l11a.clone();
s1a = l12a.clone();
rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c366::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l11a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
s1i = l6i;
s0i = s0i & s1i;
l13i = s0i;
s0a = l5a.clone();
s1i = l13i;
s0a = rt.array_load(&s0a, s1i)?.r();
l14a = s0a.take();
s0a = l11a.clone();
s1a = l12a.clone();
s2a = l14a.clone();
s3i = l2i;
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)]))?.r();
l15a = s0a.take();
s0a = l15a.clone();
if s0a.is_some() { pc = 169; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = l14a.clone();
if s0a.is_some() { pc = 144; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = l10a.clone();
s1a = l11a.clone();
s2a = l12a.clone();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
pc = 157; continue 'run;
}
144 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntry$NonTerminalImmutableMapEntry")?;
s1a = s0a.clone(); 
s2a = l11a.clone();
s3a = l12a.clone();
s4a = l14a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c572::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
pc = 157; continue 'run;
}
157 => {
l15a = s0a.take();
s0a = l5a.clone();
s1i = l13i;
s2a = l15a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 215; continue 'run;
}
169 => {
s0a = l7a.clone();
if s0a.is_some() { pc = 183; continue 'run; }
pc = 174; continue 'run;
}
174 => {
s0a = rt.new_object("java/util/IdentityHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/IdentityHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l7a = s0a.take();
pc = 183; continue 'run;
}
183 => {
s0a = l7a.clone();
s1a = l15a.clone();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/IdentityHashMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l8i = l8i.wrapping_add(1i32);
s0a = l3a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 215; continue 'run; }
pc = 203; continue 'run;
}
203 => {
s0a = l3a.clone();
l16a = s0a.take();
s0a = l16a.clone();
s0a = rt.invoke(Call::Virtual, "[Ljava/util/Map$Entry;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/util/Map$Entry;")?;
l3a = s0a.take();
pc = 215; continue 'run;
}
215 => {
s0a = l3a.clone();
s1i = l9i;
s2a = l15a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l9i = l9i.wrapping_add(-1i32);
pc = 48; continue 'run;
}
227 => {
s0a = l7a.clone();
if s0a.is_none() { pc = 269; continue 'run; }
pc = 232; continue 'run;
}
232 => {
s0a = l3a.clone();
s1i = l0i;
s2i = l0i;
s3i = l8i;
s2i = s2i.wrapping_sub(s3i);
s3a = l7a.clone();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m3, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1d = f64::from_bits(0x3ff3333333333333);
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m3, &[Value::I(s0i), Value::D(s1d)]))?.i();
l9i = s0i;
s0i = l9i;
s1i = l4i;
if s0i == s1i { pc = 269; continue 'run; }
pc = 261; continue 'run;
}
261 => {
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l3a.clone();
s2i = 1i32;
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m2, &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
269 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l5a.clone();
s4i = l6i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s0a = rt.init("com/google/common/collect/ImmutableMapEntry").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m0, &[Value::I(s0i)]))?.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 12; continue 'run;
}
12 => {
s0i = l5i;
s1i = l1i;
if s0i >= s1i { pc = 75; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/IdentityHashMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_none() { pc = 59; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l8a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l3a.clone();
s1a = l7a.clone();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/IdentityHashMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 59; continue 'run;
}
59 => {
s0a = l4a.clone();
s1i = l6i;
l6i = l6i.wrapping_add(1i32);
s2a = l7a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 69; continue 'run;
}
69 => {
l5i = l5i.wrapping_add(1i32);
pc = 12; continue 'run;
}
75 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ImmutableMapEntry"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableMapEntry")?;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "isReusable", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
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
l3i = s0i;
s0i = l3i;
if s0i == 0 { pc = 34; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableMapEntry")?;
pc = 43; continue 'run;
}
34 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntry")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 43; continue 'run;
}
43 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m21, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularImmutableMap", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/RegularImmutableMap", "table", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/common/collect/RegularImmutableMap", "mask", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l4i = s0i;
pc = 3; continue 'run;
}
3 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 83; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = l3i;
if s0i == 0 { pc = 55; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
s1a = Some(rt.intern("key"));
s2a = l2a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("="));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m17, &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 57; continue 'run;
}
55 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
57 => {
l4i = l4i.wrapping_add(1i32);
s0i = l4i;
s1i = 8i32;
if s0i <= s1i { pc = 75; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap$BucketOverflowException")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c934::m0, &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
75 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getNextInKeyBucket", "()Lcom/google/common/collect/ImmutableMapEntry;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 3; continue 'run;
}
83 => {
s0a = None;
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
s1a = rt.get_field("com/google/common/collect/RegularImmutableMap", "table", "[Lcom/google/common/collect/ImmutableMapEntry;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/RegularImmutableMap", "mask", "I", &s2a)?.i();
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
s1i = l2i;
s0i = s0i & s1i;
l3i = s0i;
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
pc = 25; continue 'run;
}
25 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 62; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMapEntry", "getNextInKeyBucket", "()Lcom/google/common/collect/ImmutableMapEntry;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 25; continue 'run;
}
62 => {
s0a = None;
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableMap", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableMap", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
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

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntrySet$RegularEntrySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularImmutableMap", "entries", "[Ljava/util/Map$Entry;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c575::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap$KeySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c936::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap$Values")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c938::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m54, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMap")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/google/common/collect/ImmutableMap", "EMPTY_ENTRY_ARRAY", "[Ljava/util/Map$Entry;")?.r();
s3a = None;
s4i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
rt.put_static("com/google/common/collect/RegularImmutableMap", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularImmutableMap",
    super_name: "com/google/common/collect/ImmutableMap",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "fromEntries", descriptor: "([Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMap;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x88, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntryArray", descriptor: "(I[Ljava/util/Map$Entry;Z)Lcom/google/common/collect/ImmutableMap;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I[Ljava/util/Map$Entry<TK;TV;>;Z)Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromEntryArrayCheckingBucketOverflow", descriptor: "(I[Ljava/util/Map$Entry;Z)Lcom/google/common/collect/ImmutableMap;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I[Ljava/util/Map$Entry<TK;TV;>;Z)Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeDuplicates", descriptor: "([Ljava/util/Map$Entry;IILjava/util/IdentityHashMap;)[Ljava/util/Map$Entry;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<TK;TV;>;IILjava/util/IdentityHashMap<Ljava/util/Map$Entry<TK;TV;>;Ljava/lang/Boolean;>;)[Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeImmutable", descriptor: "(Ljava/util/Map$Entry;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMapEntry;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map$Entry<TK;TV;>;TK;TV;)Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeImmutable", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMapEntry;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/util/Map$Entry;[Lcom/google/common/collect/ImmutableMapEntry;I)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("([Ljava/util/Map$Entry<TK;TV;>;[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkNoConflictInKeyBucket", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Lcom/google/common/collect/ImmutableMapEntry;Z)Lcom/google/common/collect/ImmutableMapEntry;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/Object;Ljava/lang/Object;Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;Z)Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;[Lcom/google/common/collect/ImmutableMapEntry;I)Ljava/lang/Object;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Object;[Lcom/google/common/collect/ImmutableMapEntry<*TV;>;I)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/BiConsumer;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-TK;-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createEntrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/google/common/collect/ImmutableMap;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lcom/google/common/collect/ImmutableMap<Ljava/lang/Object;Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "MAX_LOAD_FACTOR", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3ff3333333333333))), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_FLOODING_FPP", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3f50624dd2f1a9fc))), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_HASH_BUCKET_LENGTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "entries", descriptor: "[Ljava/util/Map$Entry;", is_static: false, constant: None, meta: Meta { access: 0x90, signature: Some("[Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "table", descriptor: "[Lcom/google/common/collect/ImmutableMapEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("[Lcom/google/common/collect/ImmutableMapEntry<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "mask", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x92, signature: None, annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
