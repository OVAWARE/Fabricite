#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i <= 0 { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 1i32;
pc = 9; continue 'run;
}
8 => {
s0i = 0i32;
pc = 9; continue 'run;
}
9 => {
s1i = l0i;
s2i = l0i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1i = s1i & s2i;
if s1i != 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s1i = 1i32;
pc = 22; continue 'run;
}
21 => {
s1i = 0i32;
pc = 22; continue 'run;
}
22 => {
s0i = s0i & s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
s1i = -1i32;
s0i = s0i ^ s1i;
s1i = -1i32;
s0i = s0i ^ s1i;
s1i = 31i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("x"));
s1i = l0i;
s0i = rt.init("com/google/common/math/MathPreconditions").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1512::m0, &[Value::R(s0a.clone()), Value::I(s1i)]))?.i();
s0a = rt.get_static("com/google/common/math/IntMath$1", "$SwitchMap$java$math$RoundingMode", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/math/RoundingMode", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 60, 2i32 => 67, 3i32 => 67, 4i32 => 75, 5i32 => 75, 6i32 => 85, 7i32 => 85, 8i32 => 85, _ => 110 }; continue 'run;
}
60 => {
s0i = l0i;
s0i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1500::m2, &[Value::I(s0i)]))?.i();
rt.init("com/google/common/math/MathPreconditions").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1512::m7, &[Value::I(s0i)]))?;
pc = 67; continue 'run;
}
67 => {
s0i = 31i32;
s1i = l0i;
s1i = rt.invoke(Call::Static, "java/lang/Integer", "numberOfLeadingZeros", "(I)I", &[Value::I(s1i)])?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
75 => {
s0i = 32i32;
s1i = l0i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s1i = rt.invoke(Call::Static, "java/lang/Integer", "numberOfLeadingZeros", "(I)I", &[Value::I(s1i)])?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
85 => {
s0i = l0i;
s0i = rt.invoke(Call::Static, "java/lang/Integer", "numberOfLeadingZeros", "(I)I", &[Value::I(s0i)])?.i();
l2i = s0i;
s0i = -1257966797i32;
s1i = l2i;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l3i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l4i;
s1i = l3i;
s2i = l0i;
s1i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1500::m3, &[Value::I(s1i), Value::I(s2i)]))?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
110 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("x"));
s1i = l0i;
s0i = rt.init("com/google/common/math/MathPreconditions").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1512::m3, &[Value::R(s0a.clone()), Value::I(s1i)]))?.i();
s0i = l0i;
s0i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1500::m9, &[Value::I(s0i)]))?.i();
l2i = s0i;
s0a = rt.get_static("com/google/common/math/IntMath$1", "$SwitchMap$java$math$RoundingMode", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/math/RoundingMode", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 68, 2i32 => 83, 3i32 => 83, 4i32 => 85, 5i32 => 85, 6i32 => 95, 7i32 => 95, 8i32 => 95, _ => 109 }; continue 'run;
}
68 => {
s0i = l2i;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1i = l0i;
if s0i != s1i { pc = 79; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0i = 1i32;
pc = 80; continue 'run;
}
79 => {
s0i = 0i32;
pc = 80; continue 'run;
}
80 => {
rt.init("com/google/common/math/MathPreconditions").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1512::m7, &[Value::I(s0i)]))?;
pc = 83; continue 'run;
}
83 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
85 => {
s0i = l2i;
s1i = l2i;
s2i = l2i;
s1i = s1i.wrapping_mul(s2i);
s2i = l0i;
s1i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1500::m3, &[Value::I(s1i), Value::I(s2i)]))?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
95 => {
s0i = l2i;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0i = l2i;
s1i = l3i;
s2i = l0i;
s1i = rt.init("com/google/common/math/IntMath").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c1500::m3, &[Value::I(s1i), Value::I(s2i)]))?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
109 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0d = s0i as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 33i32;
s0a = rt.new_array(b'B', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 8i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 8i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 8i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3i = 4i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 17i32;
s3i = 4i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 18i32;
s3i = 4i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 19i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 20i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 21i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 22i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 23i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 24i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 25i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 26i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 27i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 28i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 29i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 30i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 31i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 32i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/google/common/math/IntMath", "maxLog10ForLeadingZeros", Value::R(s0a.clone()))?;
s0i = 10i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 10i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 100i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 1000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 10000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 100000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 1000000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 10000000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 100000000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 1000000000i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/google/common/math/IntMath", "powersOf10", Value::R(s0a.clone()))?;
s0i = 10i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 31i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 316i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 3162i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 31622i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 316227i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 3162277i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 31622776i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 316227766i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 2147483647i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/google/common/math/IntMath", "halfPowersOf10", Value::R(s0a.clone()))?;
s0i = 13i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 24i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 120i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 720i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 5040i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 40320i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 362880i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 3628800i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 39916800i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 479001600i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/google/common/math/IntMath", "factorials", Value::R(s0a.clone()))?;
s0i = 17i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 2147483647i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 2147483647i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 65536i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 2345i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 477i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 193i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 110i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 75i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 58i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 49i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 43i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 39i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 37i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 35i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 34i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 34i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3i = 33i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/google/common/math/IntMath", "biggestBinomials", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/math/IntMath",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "ceilingPowerOfTwo", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floorPowerOfTwo", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPowerOfTwo", descriptor: "(I)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lessThanBranchFree", descriptor: "(II)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "log2", descriptor: "(ILjava/math/RoundingMode;)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "log10", descriptor: "(ILjava/math/RoundingMode;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "log10Floor", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pow", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sqrt", descriptor: "(ILjava/math/RoundingMode;)I", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sqrtFloor", descriptor: "(I)I", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "divide", descriptor: "(IILjava/math/RoundingMode;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mod", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gcd", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedAdd", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedSubtract", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedMultiply", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedPow", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedAdd", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedSubtract", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedMultiply", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedPow", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "factorial", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binomial", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mean", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPrime", descriptor: "(I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedAbs", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "MAX_SIGNED_POWER_OF_TWO", descriptor: "I", is_static: true, constant: Some(Constant::Int(1073741824)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_POWER_OF_SQRT2_UNSIGNED", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1257966797)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "maxLog10ForLeadingZeros", descriptor: "[B", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "powersOf10", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "halfPowersOf10", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "FLOOR_SQRT_MAX_INT", descriptor: "I", is_static: true, constant: Some(Constant::Int(46340)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "factorials", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "biggestBinomials", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
