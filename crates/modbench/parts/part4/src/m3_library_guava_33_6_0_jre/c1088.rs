#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/TopKSelector")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l0i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1088::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("comparator"));
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m52"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Comparator")?;
rt.put_field("com/google/common/collect/TopKSelector", "comparator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/collect/TopKSelector", "k", &s0a, Value::I(s1i))?;
s0i = l2i;
if s0i < 0 { pc = 30; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0i = 1i32;
pc = 31; continue 'run;
}
30 => {
s0i = 0i32;
pc = 31; continue 'run;
}
31 => {
s1a = Some(rt.intern("k (%s) must be >= 0"));
s2i = l2i;
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m5"), &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?;
s0i = l2i;
s1i = 1073741823i32;
if s0i > s1i { pc = 47; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 1i32;
pc = 48; continue 'run;
}
47 => {
s0i = 0i32;
pc = 48; continue 'run;
}
48 => {
s1a = Some(rt.intern("k (%s) must be <= Integer.MAX_VALUE / 2"));
s2i = l2i;
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m5"), &[Value::I(s0i), Value::R(s1a.clone()), Value::I(s2i)]))?;
s0a = l0a.clone();
s1i = l2i;
s2i = 2i32;
s1i = rt.invoke(Call::Static, "java/lang/Math", "multiplyExact", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/common/collect/TopKSelector", "buffer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s0a)?.i();
if s0i != 0 { pc = 8; continue 'run; }
pc = 7; continue 'run;
}
7 => {
return Ok(Value::Void);
}
8 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s0a)?.i();
if s0i != 0 { pc = 35; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s0a, Value::I(s1i))?;
pc = 145; continue 'run;
}
35 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
if s0i >= s1i { pc = 91; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "threshold", "Ljava/lang/Object;", &s2a)?.r();
s2a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i <= 0 { pc = 145; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
pc = 145; continue 'run;
}
91 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "threshold", "Ljava/lang/Object;", &s2a)?.r();
s2a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i >= 0 { pc = 145; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s0a)?.i();
s1i = 2i32;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s2a)?.i();
s1i = s1i.wrapping_mul(s2i);
if s0i != s1i { pc = 145; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1088::m6, &[Value::R(s0a.clone())])?;
pc = 145; continue 'run;
}
145 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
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
s0i = 0i32;
l1i = s0i;
s0i = 2i32;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
s0i = s0i.wrapping_mul(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0i = 0i32;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
s1a = rt.get_static("java/math/RoundingMode", "CEILING", "Ljava/math/RoundingMode;")?.r();
s0i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1500::m4, &[Value::I(s0i), Value::R(s1a.clone())]))?.i();
s1i = 3i32;
s0i = s0i.wrapping_mul(s1i);
l5i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l1i;
s1i = l2i;
if s0i >= s1i { pc = 126; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l6i = s0i;
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3i = l6i;
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c1088::m7, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.i();
l7i = s0i;
s0i = l7i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
if s0i <= s1i { pc = 70; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0i = l7i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
pc = 91; continue 'run;
}
70 => {
s0i = l7i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
if s0i >= s1i { pc = 126; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0i = l7i;
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l1i = s0i;
s0i = l7i;
l3i = s0i;
pc = 91; continue 'run;
}
91 => {
l4i = l4i.wrapping_add(1i32);
s0i = l4i;
s1i = l5i;
if s0i < s1i { pc = 123; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1i = l1i;
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 126; continue 'run;
}
123 => {
pc = 29; continue 'run;
}
126 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l6i = s0i;
pc = 152; continue 'run;
}
152 => {
s0i = l6i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
if s0i >= s1i { pc = 207; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l6i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s1a.clone())]))?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "threshold", "Ljava/lang/Object;", &s2a)?.r();
s2a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i <= 0 { pc = 201; continue 'run; }
pc = 190; continue 'run;
}
190 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l6i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
pc = 201; continue 'run;
}
201 => {
l6i = l6i.wrapping_add(1i32);
pc = 152; continue 'run;
}
207 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0i = l1i;
l5i = s0i;
s0i = l1i;
l6i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l6i;
s1i = l2i;
if s0i >= s1i { pc = 76; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l6i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c904::m0, &[Value::R(s1a.clone())]))?.r();
s2a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i >= 0 { pc = 70; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s1i = l5i;
s2i = l6i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1088::m8, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
l5i = l5i.wrapping_add(1i32);
pc = 70; continue 'run;
}
70 => {
l6i = l6i.wrapping_add(1i32);
pc = 29; continue 'run;
}
76 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l5i;
s2a = l4a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0i = l5i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2a = l3a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/common/collect/TopKSelector", "offer", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 0; continue 'run;
}
22 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s2a)?.i();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/TopKSelector", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
if s0i <= s1i { pc = 69; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s2a)?.r();
s2i = rt.array_length(&s2a)?;
s3a = None;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([Ljava/lang/Object;IILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s1a)?.i();
rt.put_field("com/google/common/collect/TopKSelector", "bufferSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TopKSelector", "buffer", "[Ljava/lang/Object;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/TopKSelector", "k", "I", &s2a)?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
rt.put_field("com/google/common/collect/TopKSelector", "threshold", &s0a, Value::R(s1a.clone()))?;
pc = 69; continue 'run;
}
69 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/TopKSelector", "bufferSize", "I", &s1a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/TopKSelector",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "least", descriptor: "(I)Lcom/google/common/collect/TopKSelector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/Comparable<-TT;>;>(I)Lcom/google/common/collect/TopKSelector<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "least", descriptor: "(ILjava/util/Comparator;)Lcom/google/common/collect/TopKSelector;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(ILjava/util/Comparator<-TT;>;)Lcom/google/common/collect/TopKSelector<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatest", descriptor: "(I)Lcom/google/common/collect/TopKSelector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/Comparable<-TT;>;>(I)Lcom/google/common/collect/TopKSelector<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatest", descriptor: "(ILjava/util/Comparator;)Lcom/google/common/collect/TopKSelector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(ILjava/util/Comparator<-TT;>;)Lcom/google/common/collect/TopKSelector<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;I)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Comparator<-TT;>;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "offer", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "partition", descriptor: "(III)I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(II)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/TopKSelector;)Lcom/google/common/collect/TopKSelector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/TopKSelector<TT;>;)Lcom/google/common/collect/TopKSelector<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "offerAll", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "offerAll", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "topK", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "k", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "comparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Comparator<-TT;>;"), annotations: &[] } }, FieldInfo { name: "buffer", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("[TT;"), annotations: &[] } }, FieldInfo { name: "bufferSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "threshold", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("TT;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
