#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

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
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1i = 1024i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "knownSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1j = l2j;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0i = l4i;
s1i = 4096i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 58; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l4i;
s1i = s1i | s2i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "characteristics", &s0a, Value::I(s1i))?;
pc = 68; continue 'run;
}
58 => {
s0a = l0a.clone();
s1i = 16448i32;
s2i = l4i;
s1i = s1i | s2i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "characteristics", &s0a, Value::I(s1i))?;
pc = 68; continue 'run;
}
68 => {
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
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 29; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSpliterator", "tryAdvance", "(Ljava/util/function/Consumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 27; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
pc = 27; continue 'run;
}
27 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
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
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSpliterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1j = 0i64;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &s0a)?.r();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSpliterator", "estimateSize", "()J", &[Value::R(s0a.clone())])?.j();
return Ok(Value::J(s0j));
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0j = 0i64;
return Ok(Value::J(s0j));
}
31 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "knownSize", "Z", &s0a)?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 54; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "characteristics", "I", &s0a)?.i();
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
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "characteristics", "I", &s3a)?.i();
s0a = rt.init("it/unimi/dsi/fastutil/objects/ObjectSpliterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c10674::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.r();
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
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "knownSize", "Z", &s0a)?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s0a)?.j();
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 46; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s0a)?.i();
s0j = s0i as i64;
s1a = l0a.clone();
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s0i = s0j as i32;
pc = 50; continue 'run;
}
46 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s0a)?.i();
pc = 50; continue 'run;
}
50 => {
l1i = s0i;
s0i = l1i;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 58; continue 'run;
}
58 => {
s0i = l3i;
s1i = l1i;
if s0i >= s1i { pc = 103; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 103; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s2a)?.r();
s2a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
pc = 58; continue 'run;
}
103 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 180; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 180; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 132; continue 'run;
}
132 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 180; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 180; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s2a)?.r();
s2a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
pc = 132; continue 'run;
}
180 => {
s0a = l0a.clone();
s1i = 33554432i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", "I", &s2a)?.i();
s3i = 1024i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "nextBatchSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "makeForSplit", "([Ljava/lang/Object;I)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 231; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSpliterator", "trySplit", "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
231 => {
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/objects/ObjectBigListIterator"));
if s0i == 0 { pc = 69; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/ObjectBigListIterator")?;
s1j = l1j;
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectBigListIterator", "skip", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)])?.j();
l3j = s0j;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2j = l3j;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 131; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "iter", "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &s0a)?.r();
s1j = l1j;
s2j = 2147483647i64;
s1j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s1j), Value::J(s2j)])?.j();
s1i = rt.init("it/unimi/dsi/fastutil/SafeMath").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c23::m7"), &[Value::J(s1j)]))?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "skip", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", "J", &s1a)?.j();
s2i = l5i;
s2j = s2i as i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "size", &s0a, Value::J(s1j))?;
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
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator", "trySplit", "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;JI)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;JI)V"), annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "([Ljava/lang/Object;I)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("([TK;I)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BATCH_INCREMENT_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BATCH_MAX_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(33554432)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "iter", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;"), annotations: &[] } }, FieldInfo { name: "characteristics", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "knownSize", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "nextBatchSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "delegate", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] },
    record: &[],
};
