#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s3a = l1a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList", "size", "I", &s3a)?.i();
s4i = 0i32;
rt.enter(crate::m7_library_fastutil::c8791::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "hasSplit", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 61; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
s1i = l3i;
if s0i <= s1i { pc = 61; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("pos "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" must be <= max "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l3i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
61 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "max", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "hasSplit", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "hasSplit", "Z", &s0a)?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "max", "I", &s0a)?.i();
pc = 21; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "this$0", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList", "size", "I", &s0a)?.i();
pc = 21; continue 'run;
}
21 => {
return Ok(Value::I(s0i));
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
s0i = 16720i32;
return Ok(Value::I(s0i));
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c8791::m2, &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s0j = s0i as i64;
return Ok(Value::J(s0j));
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
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.enter(crate::m7_library_fastutil::c8791::m2, &[Value::R(s1a.clone())])?.i();
if s0i < s1i { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "this$0", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList", "a", "[J", &s1a)?.r();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s3a, Value::I(s4i))?;
s1j = rt.array_load(&s1a, s2i)?.j();
rt.invoke(Call::Interface, "java/util/function/LongConsumer", "accept", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0i = 1i32;
return Ok(Value::I(s0i));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "this$0", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList", "a", "[J", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c8791::m2, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i >= s1i { pc = 46; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s2a)?.i();
s1j = rt.array_load(&s1a, s2i)?.j();
rt.invoke(Call::Interface, "java/util/function/LongConsumer", "accept", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s0a, Value::I(s1i))?;
pc = 13; continue 'run;
}
46 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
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
s0i = rt.enter(crate::m7_library_fastutil::c8791::m2, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i < s1i { pc = 48; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0j = 0i64;
return Ok(Value::J(s0j));
}
48 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0j = l1j;
s1i = l4i;
s1j = s1i as i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 80; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s1a)?.i();
s1j = s1i as i64;
s2j = l1j;
s1j = s1j.wrapping_add(s2j);
s1i = rt.init("it/unimi/dsi/fastutil/SafeMath").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c23::m7"), &[Value::J(s1j)]))?.i();
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s0a, Value::I(s1i))?;
s0j = l1j;
return Ok(Value::J(s0j));
}
80 => {
s0i = l4i;
s0j = s0i as i64;
l1j = s0j;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s0a, Value::I(s1i))?;
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c8791::m2, &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_shr(s1i as u32);
l2i = s0i;
s0i = l2i;
s1i = 1i32;
if s0i > s1i { pc = 21; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "max", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0i = l3i;
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", "I", &s0a)?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "hasSplit", &s0a, Value::I(s1i))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "this$0", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s2a)?.r();
s3i = l5i;
s4i = l4i;
s5i = 1i32;
rt.enter(crate::m7_library_fastutil::c8791::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "trySplit", "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/util/function/LongConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "forEachRemaining", "(Ljava/util/function/LongConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/function/LongConsumer")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "tryAdvance", "(Ljava/util/function/LongConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "trySplit", "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "trySplit", "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("it/unimi/dsi/fastutil/longs/LongArrayList"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/longs/LongArrayList$Spliterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/longs/LongSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongArrayList;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongArrayList;IIZ)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getWorkingMax", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/LongConsumer;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/LongConsumer;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfLong;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfPrimitive;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "hasSplit", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "pos", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "max", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/longs/LongArrayList;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
