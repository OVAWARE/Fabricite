#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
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
s1j = 9223372036854775807i64;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1i = 1024i32;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 256i32;
s2i = l2i;
s1i = s1i | s2i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "characteristics", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "knownSize", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2j = args.get(2).map_or(0i64, |value| value.j());
    l4i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1j = 9223372036854775807i64;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1i = 1024i32;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "knownSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1j = l2j;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0i = l4i;
s1i = 4096i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 60; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s1i = 256i32;
s2i = l4i;
s1i = s1i | s2i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "characteristics", &s0a, Value::I(s1i))?;
pc = 70; continue 'run;
}
60 => {
s0a = l0a.clone();
s1i = 16704i32;
s2i = l4i;
s1i = s1i | s2i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "characteristics", &s0a, Value::I(s1i))?;
pc = 70; continue 'run;
}
70 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 29; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "tryAdvance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 27; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
pc = 27; continue 'run;
}
27 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
43 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s1a)?.r();
s1f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "forEachRemaining", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1j = 0i64;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "estimateSize", "()J", &[Value::R(s0a.clone())])?.j();
return Ok(Value::J(s0j));
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0j = 0i64;
return Ok(Value::J(s0j));
}
31 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "knownSize", "Z", &s0a)?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 54; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
pc = 57; continue 'run;
}
54 => {
s0j = 9223372036854775807i64;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::J(s0j));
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
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "characteristics", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 0i32;
s2i = l2i;
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "characteristics", "I", &s3a)?.i();
s0a = rt.init("it/unimi/dsi/fastutil/floats/FloatSpliterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c6043::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "knownSize", "Z", &s0a)?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 46; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s0a)?.i();
s0j = s0i as i64;
s1a = l0a.clone();
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s0i = s0j as i32;
pc = 50; continue 'run;
}
46 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s0a)?.i();
pc = 50; continue 'run;
}
50 => {
l1i = s0i;
s0i = l1i;
s0a = rt.new_array(b'F', s0i)?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 57; continue 'run;
}
57 => {
s0i = l3i;
s1i = l1i;
if s0i >= s1i { pc = 102; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 102; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s2a)?.r();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
pc = 57; continue 'run;
}
102 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 179; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 179; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 131; continue 'run;
}
131 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 179; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 179; continue 'run; }
pc = 151; continue 'run;
}
151 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s2a)?.r();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
pc = 131; continue 'run;
}
179 => {
s0a = l0a.clone();
s1i = 33554432i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s2a)?.i();
s3i = 1024i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "nextBatchSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "makeForSplit", "([FI)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 230; continue 'run; }
pc = 216; continue 'run;
}
216 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "trySplit", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
230 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 33; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Argument must be nonnegative: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l1j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatBigListIterator"));
if s0i == 0 { pc = 69; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatBigListIterator")?;
s1j = l1j;
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatBigListIterator", "skip", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)])?.j();
l3j = s0j;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = l3j;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0j = l3j;
return Ok(Value::J(s0j));
}
69 => {
s0j = 0i64;
l3j = s0j;
pc = 71; continue 'run;
}
71 => {
s0j = l3j;
s1j = l1j;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 131; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 131; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/floats/FloatIterator;", &s0a)?.r();
s1j = l1j;
s2j = 2147483647i64;
s1j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s1j), Value::J(s2j)])?.j();
s1i = rt.init("it/unimi/dsi/fastutil/SafeMath").and_then(|()| rt.enter(crate::m7_library_fastutil::c23::m7, &[Value::J(s1j)]))?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "skip", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2i = l5i;
s2j = s2i as i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0j = l3j;
s1i = l5i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l3j = s0j;
pc = 71; continue 'run;
}
131 => {
s0j = l3j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "tryAdvance", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "trySplit", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator", "trySplit", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/floats/FloatSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;JI)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "([FI)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfPrimitive;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BATCH_INCREMENT_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BATCH_MAX_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(33554432)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "iter", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "characteristics", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "knownSize", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "nextBatchSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "delegate", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
