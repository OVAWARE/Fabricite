#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m7_library_fastutil::c9157::m0"), &[Value::R(s0a.clone())])?;
s0f = l2f;
s1f = f32::from_bits(0x0);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i <= 0 { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0f = l2f;
s1f = f32::from_bits(0x3f800000);
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 26; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Load factor must be greater than 0 and smaller than 1"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
26 => {
s0i = l1i;
if s0i >= 0 { pc = 40; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("The expected number of elements must be nonnegative"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l0a.clone();
s2i = l1i;
s3f = l2f;
s2i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m14"), &[Value::I(s2i), Value::F(s3f)]))?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", &s2a, Value::I(s3i))?;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "minN", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2f = l2f;
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m12"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 16i32;
s2f = f32::from_bits(0x3f400000);
rt.enter(crate::m7_library_fastutil::c10634::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
s3f = f32::from_bits(0x3f400000);
rt.enter(crate::m7_library_fastutil::c10634::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::F(s3f)])?;
l1a = s0a.take();
s0a = l0a.clone();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 20; continue 'run;
}
20 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 75; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 69; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Duplicate element "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
69 => {
l4i = l4i.wrapping_add(1i32);
pc = 20; continue 'run;
}
75 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
pc = 20; continue 'run;
}
16 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
pc = 20; continue 'run;
}
20 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s1a)?.f();
s0i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m14"), &[Value::I(s0i), Value::F(s1f)]))?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
if s0i <= s1i { pc = 22; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 1073741824i64;
s1j = 2i64;
s2j = l1j;
s2f = s2j as f32;
s3a = l0a.clone();
s3f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s3a)?.f();
s2f = s2f / s3f;
s2d = s2f as f64;
s2d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s2d)])?.d();
s2j = s2d as i64;
s2j = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m11"), &[Value::J(s2j)]))?.j();
s1j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s1j), Value::J(s2j)])?.j();
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s0i = s0j as i32;
l3i = s0i;
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
if s0i <= s1i { pc = 42; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s1i = l3i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 42; continue 'run;
}
42 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s0a)?.f();
s0d = s0f as f64;
s1d = f64::from_bits(0x3fe0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i > 0 { pc = 25; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "ensureCapacity", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 41; continue 'run;
}
25 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s1j = s1i as i64;
rt.enter(crate::m7_library_fastutil::c10634::m23, &[Value::R(s0a.clone()), Value::J(s1j)])?;
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "it/unimi/dsi/fastutil/objects/AbstractObjectSet", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
pc = 92; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l2i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
if s0a.is_none() { pc = 87; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
59 => {
s0a = l4a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l2i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
if s0a.is_none() { pc = 87; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
87 => {
s0a = l4a.clone();
s1i = l2i;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 92; continue 'run;
}
92 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s1a, Value::I(s2i))?;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", "I", &s1a)?.i();
if s0i < s1i { pc = 127; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m14"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 127; continue 'run;
}
127 => {
s0i = 1i32;
return Ok(Value::I(s0i));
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
pc = 100; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l2i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
if s0a.is_none() { pc = 95; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
67 => {
s0a = l4a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l2i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
if s0a.is_none() { pc = 95; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
95 => {
s0a = l4a.clone();
s1i = l2i;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 100; continue 'run;
}
100 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s1a, Value::I(s2i))?;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", "I", &s1a)?.i();
if s0i < s1i { pc = 135; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m14"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 135; continue 'run;
}
135 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l5a = s0a.take();
pc = 6; continue 'run;
}
6 => {
s0i = l1i;
s1i = s0i; 
l2i = s1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l1i = s0i;
pc = 17; continue 'run;
}
17 => {
s0a = l5a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l4a = s1a.take();
if s0a.is_some() { pc = 33; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l5a.clone();
s1i = l2i;
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
33 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s0i)]))?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l3i = s0i;
s0i = l2i;
s1i = l1i;
if s0i > s1i { pc = 65; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 90; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = l3i;
s1i = l1i;
if s0i <= s1i { pc = 78; continue 'run; }
pc = 62; continue 'run;
}
62 => {
pc = 90; continue 'run;
}
65 => {
s0i = l2i;
s1i = l3i;
if s0i < s1i { pc = 78; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = l3i;
s1i = l1i;
if s0i <= s1i { pc = 78; continue 'run; }
pc = 75; continue 'run;
}
75 => {
pc = 90; continue 'run;
}
78 => {
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l1i = s0i;
pc = 17; continue 'run;
}
90 => {
s0a = l5a.clone();
s1i = l2i;
s2a = l4a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 6; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "shiftKeys", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "minN", "I", &s1a)?.i();
if s0i <= s1i { pc = 58; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", "I", &s1a)?.i();
s2i = 4i32;
s1i = rt.idiv(s1i, s2i)?;
if s0i >= s1i { pc = 58; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
s1i = 16i32;
if s0i <= s1i { pc = 58; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 2i32;
s1i = rt.idiv(s1i, s2i)?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 58; continue 'run;
}
58 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "minN", "I", &s1a)?.i();
if s0i <= s1i { pc = 68; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", "I", &s1a)?.i();
s2i = 4i32;
s1i = rt.idiv(s1i, s2i)?;
if s0i >= s1i { pc = 68; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
s1i = 16i32;
if s0i <= s1i { pc = 68; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 2i32;
s1i = rt.idiv(s1i, s2i)?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 68; continue 'run;
}
68 => {
s0i = 1i32;
return Ok(Value::I(s0i));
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
let mut l4i: i32 = 0i32;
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
if s0a.is_some() { pc = 18; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c10634::m29, &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 47; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
47 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s1i = l4i;
s0i = rt.enter(crate::m7_library_fastutil::c10634::m28, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
62 => {
s0a = l3a.clone();
s1i = l4i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 83; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
83 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l0a.clone();
s1i = l4i;
s0i = rt.enter(crate::m7_library_fastutil::c10634::m28, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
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
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
}
9 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
48 => {
s0a = l3a.clone();
s1i = l4i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = 1i32;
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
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
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 43; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
43 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = l3a.clone();
s1i = l4i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l4i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
if s0a.is_some() { pc = 74; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
74 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
if s0i != 0 { pc = 8; continue 'run; }
pc = 7; continue 'run;
}
7 => {
return Ok(Value::Void);
}
8 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = None;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m7_library_fastutil::c10632::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c10633::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
l3i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 54; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 29; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 29; continue 'run;
}
54 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "trim", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0f = s0i as f32;
s1a = l0a.clone();
s1f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s1a)?.f();
s0f = s0f / s1f;
s0d = s0f as f64;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
s0i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m10"), &[Value::I(s0i)]))?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
if s0i >= s1i { pc = 39; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1i = l2i;
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m12"), &[Value::I(s1i), Value::F(s2f)]))?.i();
if s0i <= s1i { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
41 => {
s0a = l0a.clone();
s1i = l2i;
match rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "rehash", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 52; continue 'run;
}
49 => {
l3a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
52 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/OutOfMemoryError") { s0a = Some(thrown.0); pc = 49; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l4a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
l5i = s0i;
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c10634::m21, &[Value::R(s0a.clone())])?.i();
l7i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l7i;
l7i = l7i.wrapping_add(-1i32);
if s0i == 0 { pc = 101; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l2a.clone();
l5i = l5i.wrapping_add(-1i32);
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 50; continue 'run; }
pc = 47; continue 'run;
}
47 => {
pc = 37; continue 'run;
}
50 => {
s0a = l4a.clone();
s1a = l2a.clone();
s2i = l5i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2i = l3i;
s1i = s1i & s2i;
s2i = s1i; 
l6i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 89; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l4a.clone();
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2i = l3i;
s1i = s1i & s2i;
s2i = s1i; 
l6i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 89; continue 'run; }
pc = 86; continue 'run;
}
86 => {
pc = 71; continue 'run;
}
89 => {
s0a = l4a.clone();
s1i = l6i;
s2a = l2a.clone();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 29; continue 'run;
}
101 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m12"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l1a = s0a.take();
pc = 20; continue 'run;
}
11 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/InternalError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InternalError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/CloneNotSupportedException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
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
s0i = 0i32;
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c10634::m21, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 59; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 35; continue 'run; }
pc = 29; continue 'run;
}
29 => {
l4i = l4i.wrapping_add(1i32);
pc = 22; continue 'run;
}
35 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 53; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l1i;
s1a = l2a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
pc = 53; continue 'run;
}
53 => {
l4i = l4i.wrapping_add(1i32);
pc = 15; continue 'run;
}
59 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "iterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "defaultWriteObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 34; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeObject", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 14; continue 'run;
}
34 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "defaultReadObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m14"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2a = l0a.clone();
s2f = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "f", "F", &s2a)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m12"), &[Value::I(s1i), Value::F(s2f)]))?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "maxFill", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", &s1a, Value::R(s2a.clone()))?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
l4i = s0i;
pc = 65; continue 'run;
}
65 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 144; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readObject", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 96; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s0a)?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
pc = 136; continue 'run;
}
96 => {
s0a = l2a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s1i)]))?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l5i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 136; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l2a.clone();
s1i = l5i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s2a)?.i();
s1i = s1i & s2i;
s2i = s1i; 
l5i = s2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 136; continue 'run; }
pc = 133; continue 'run;
}
133 => {
pc = 116; continue 'run;
}
136 => {
s0a = l2a.clone();
s1i = l5i;
s2a = l3a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 65; continue 'run;
}
144 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "spliterator", "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "iterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "clone", "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c10634::m21, &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Construct { owner: "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", descriptor: "()V" }, vec![]);
s1a = rt.make_lambda("java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Outside { call: Call::Virtual, owner: "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", name: "add", descriptor: "(Ljava/lang/Object;)Z" }, vec![]);
s2a = rt.make_lambda("java/util/function/BinaryOperator", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m7_library_fastutil::c10634::m18, descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: false }, vec![]);
s3i = 1i32;
s3a = rt.new_ref_array("java/util/stream/Collector$Characteristics", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = rt.get_static("java/util/stream/Collector$Characteristics", "UNORDERED", "Ljava/util/stream/Collector$Characteristics;")?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/stream/Collector", "of", "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BinaryOperator;[Ljava/util/stream/Collector$Characteristics;)Ljava/util/stream/Collector;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "TO_SET_COLLECTOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet",
    super_name: "it/unimi/dsi/fastutil/objects/AbstractObjectSet",
    interfaces: &["java/io/Serializable", "java/lang/Cloneable", "it/unimi/dsi/fastutil/Hash"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(IF)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+TK;>;F)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectCollection;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectCollection<+TK;>;F)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectCollection;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectCollection<+TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TK;>;F)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;IIF)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("([TK;IIF)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("([TK;F)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "([Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;>([TK;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toSet", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Ljava/util/stream/Collector<TK;*Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toSetWithExpectedSize", descriptor: "(I)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(I)Ljava/util/stream/Collector<TK;*Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "realSize", descriptor: "()I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "(I)V", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryCapacity", descriptor: "(J)V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addOrGet", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "shiftKeys", descriptor: "(I)V", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeEntry", descriptor: "(I)Z", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeNullEntry", descriptor: "()Z", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "()Z", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "(I)Z", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rehash", descriptor: "(I)V", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeObject", descriptor: "(Ljava/io/ObjectOutputStream;)V", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkTable", descriptor: "()V", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;)I", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toSetWithExpectedSize$0", descriptor: "(I)Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ASSERTS", descriptor: "Z", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "key", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: Some("[TK;"), annotations: &[] } }, FieldInfo { name: "mask", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "containsNull", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "n", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "maxFill", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "minN", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x94, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "f", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x14, signature: None, annotations: &[] } }, FieldInfo { name: "TO_SET_COLLECTOR", descriptor: "Ljava/util/stream/Collector;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/stream/Collector<Ljava/lang/Object;*Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<Ljava/lang/Object;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;>Lit/unimi/dsi/fastutil/objects/AbstractObjectSet<TK;>;Ljava/io/Serializable;Ljava/lang/Cloneable;Lit/unimi/dsi/fastutil/Hash;"), annotations: &[] },
    record: &[],
};
