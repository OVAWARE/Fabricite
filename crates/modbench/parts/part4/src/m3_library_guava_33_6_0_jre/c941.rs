#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14i: i32 = 0i32;
let mut l15i: i32 = 0i32;
let mut l16i: i32 = 0i32;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l19i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s0a = rt.new_ref_array("com/google/common/collect/Multisets$ImmutableEntry", s0i)?;
l2a = s0a.take();
s0i = l1i;
if s0i != 0 { pc = 33; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMultiset")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = rt.get_static("com/google/common/collect/RegularImmutableMultiset", "EMPTY_ARRAY", "[Lcom/google/common/collect/Multisets$ImmutableEntry;")?.r();
s4i = 0i32;
s5i = 0i32;
s6a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c941::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
33 => {
s0i = l1i;
s1d = f64::from_bits(0x3ff0000000000000);
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m3, &[Value::I(s0i), Value::D(s1d)]))?.i();
l3i = s0i;
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l3i;
s0a = rt.new_ref_array("com/google/common/collect/Multisets$ImmutableEntry", s0i)?;
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
s0j = 0i64;
l8j = s0j;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
pc = 67; continue 'run;
}
67 => {
s0a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 247; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
l11a = s0a.take();
s0a = l11a.clone();
l12a = s0a.take();
s0a = l12a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
l13a = s0a.take();
s0a = l12a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s0a.clone())])?.i();
l14i = s0i;
s0a = l13a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
l15i = s0i;
s0i = l15i;
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
s1i = l4i;
s0i = s0i & s1i;
l16i = s0i;
s0a = l5a.clone();
s1i = l16i;
s0a = rt.array_load(&s0a, s1i)?.r();
l17a = s0a.take();
s0a = l17a.clone();
if s0a.is_some() { pc = 195; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = l12a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multisets$ImmutableEntry"));
if s0i == 0 { pc = 163; continue 'run; }
pc = 151; continue 'run;
}
151 => {
s0a = l12a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/RegularImmutableMultiset$NonTerminalEntry"));
if s0i != 0 { pc = 163; continue 'run; }
pc = 159; continue 'run;
}
159 => {
s0i = 1i32;
pc = 164; continue 'run;
}
163 => {
s0i = 0i32;
pc = 164; continue 'run;
}
164 => {
l19i = s0i;
s0i = l19i;
if s0i == 0 { pc = 179; continue 'run; }
pc = 171; continue 'run;
}
171 => {
s0a = l12a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multisets$ImmutableEntry")?;
pc = 190; continue 'run;
}
179 => {
s0a = rt.new_object("com/google/common/collect/Multisets$ImmutableEntry")?;
s1a = s0a.clone(); 
s2a = l13a.clone();
s3i = l14i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c893::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
pc = 190; continue 'run;
}
190 => {
l18a = s0a.take();
pc = 210; continue 'run;
}
195 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMultiset$NonTerminalEntry")?;
s1a = s0a.clone(); 
s2a = l13a.clone();
s3i = l14i;
s4a = l17a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c940::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
l18a = s0a.take();
pc = 210; continue 'run;
}
210 => {
s0i = l7i;
s1i = l15i;
s2i = l14i;
s1i = s1i ^ s2i;
s0i = s0i.wrapping_add(s1i);
l7i = s0i;
s0a = l2a.clone();
s1i = l6i;
l6i = l6i.wrapping_add(1i32);
s2a = l18a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l5a.clone();
s1i = l16i;
s2a = l18a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0j = l8j;
s1i = l14i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l8j = s0j;
pc = 67; continue 'run;
}
247 => {
s0a = l5a.clone();
s0i = rt.init("com/google/common/collect/RegularImmutableMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c941::m1, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 265; continue 'run; }
pc = 255; continue 'run;
}
255 => {
s0a = l2a.clone();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m21, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/JdkBackedImmutableMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c683::m0, &[Value::R(s0a.clone())]))?.r();
pc = 283; continue 'run;
}
265 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableMultiset")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l5a.clone();
s4j = l8j;
s4i = rt.init("com/google/common/primitives/Ints").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1576::m3, &[Value::J(s4j)]))?.i();
s5i = l7i;
s6a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c941::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i), Value::R(s6a.clone())])?;
pc = 283; continue 'run;
}
283 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 43; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
l3a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 37; continue 'run; }
pc = 18; continue 'run;
}
18 => {
l2i = l2i.wrapping_add(1i32);
s0i = l2i;
s1i = 9i32;
if s0i <= s1i { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
29 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$ImmutableEntry", "nextInBucket", "()Lcom/google/common/collect/Multisets$ImmutableEntry;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 14; continue 'run;
}
37 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c597::m14, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "hashTable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "hashCode", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "elementSet", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "hashTable", "[Lcom/google/common/collect/Multisets$ImmutableEntry;", &s0a)?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c536::m2, &[Value::R(s0a.clone())]))?.i();
l3i = s0i;
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
s1i = s1i & s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
pc = 35; continue 'run;
}
35 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 68; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$ImmutableEntry", "getElement", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$ImmutableEntry", "getCount", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
58 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Multisets$ImmutableEntry", "nextInBucket", "()Lcom/google/common/collect/Multisets$ImmutableEntry;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 35; continue 'run;
}
68 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "elementSet", "Lcom/google/common/collect/ImmutableSet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 32; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/ImmutableMultiset$ElementSet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "entries", "[Lcom/google/common/collect/Multisets$ImmutableEntry;", &s3a)?.r();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c593::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/RegularImmutableMultiset", "elementSet", &s1a, Value::R(s2a.clone()))?;
pc = 33; continue 'run;
}
32 => {
s0a = l1a.clone();
pc = 33; continue 'run;
}
33 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "entries", "[Lcom/google/common/collect/Multisets$ImmutableEntry;", &s0a)?.r();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/RegularImmutableMultiset", "hashCode", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c597::m30, &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableMultiset", "elementSet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_ref_array("com/google/common/collect/Multisets$ImmutableEntry", s0i)?;
rt.put_static("com/google/common/collect/RegularImmutableMultiset", "EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
s0a = rt.init("com/google/common/collect/RegularImmutableMultiset").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c941::m0, &[Value::R(s0a.clone())]))?.r();
rt.put_static("com/google/common/collect/RegularImmutableMultiset", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularImmutableMultiset",
    super_name: "com/google/common/collect/ImmutableMultiset",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Ljava/util/Collection;)Lcom/google/common/collect/ImmutableMultiset;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<+Lcom/google/common/collect/Multiset$Entry<+TE;>;>;)Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashFloodingDetected", descriptor: "([Lcom/google/common/collect/Multisets$ImmutableEntry;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("([Lcom/google/common/collect/Multisets$ImmutableEntry<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Lcom/google/common/collect/Multisets$ImmutableEntry;[Lcom/google/common/collect/Multisets$ImmutableEntry;IILcom/google/common/collect/ImmutableSet;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("([Lcom/google/common/collect/Multisets$ImmutableEntry<TE;>;[Lcom/google/common/collect/Multisets$ImmutableEntry<*>;IILcom/google/common/collect/ImmutableSet<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "count", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "elementSet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getEntry", descriptor: "(I)Lcom/google/common/collect/Multiset$Entry;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(I)Lcom/google/common/collect/Multiset$Entry<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "elementSet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ARRAY", descriptor: "[Lcom/google/common/collect/Multisets$ImmutableEntry;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("[Lcom/google/common/collect/Multisets$ImmutableEntry<*>;"), annotations: &[] } }, FieldInfo { name: "EMPTY", descriptor: "Lcom/google/common/collect/ImmutableMultiset;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lcom/google/common/collect/ImmutableMultiset<Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "MAX_LOAD_FACTOR", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3ff0000000000000))), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_FLOODING_FPP", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0x3f50624dd2f1a9fc))), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_HASH_BUCKET_LENGTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(9)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "entries", descriptor: "[Lcom/google/common/collect/Multisets$ImmutableEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("[Lcom/google/common/collect/Multisets$ImmutableEntry<TE;>;"), annotations: &[] } }, FieldInfo { name: "hashTable", descriptor: "[Lcom/google/common/collect/Multisets$ImmutableEntry;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("[Lcom/google/common/collect/Multisets$ImmutableEntry<*>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x92, signature: None, annotations: &[] } }, FieldInfo { name: "hashCode", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x92, signature: None, annotations: &[] } }, FieldInfo { name: "elementSet", descriptor: "Lcom/google/common/collect/ImmutableSet;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] },
    record: &[],
};
