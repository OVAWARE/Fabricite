#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", &s0a, Value::I(s1i))?;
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
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s2a)?.r();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
45 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s1a)?.i();
if s0i >= s1i { pc = 117; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 104; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s3a, Value::I(s4i))?;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
104 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
pc = 53; continue 'run;
}
117 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s2a)?.r();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s1a)?.i();
if s0i >= s1i { pc = 100; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 87; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", &s0a, Value::I(s1i))?;
pc = 87; continue 'run;
}
87 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
pc = 45; continue 'run;
}
100 => {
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", "Z", &s0a)?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 13; continue 'run;
}
11 => {
s0i = 65i32;
pc = 13; continue 'run;
}
13 => {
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", "Z", &s0a)?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s0j = s0i as i64;
return Ok(Value::J(s0j));
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "c", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s0j = s0i as i64;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.init("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet").and_then(|()| rt.enter(crate::m11_library_fastutil::c10634::m50, &[Value::R(s1a.clone())]))?.i();
s1d = s1i as f64;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s2a)?.r();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s2a)?.i();
s2d = s2i as f64;
s1d = s1d / s2d;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s2a)?.i();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s3a)?.i();
s2i = s2i.wrapping_sub(s3i);
s2d = s2i as f64;
s1d = s1d * s2d;
s1j = s1d as i64;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", "Z", &s2a)?.i();
if s2i == 0 { pc = 74; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s2i = 1i32;
pc = 75; continue 'run;
}
74 => {
s2i = 0i32;
pc = 75; continue 'run;
}
75 => {
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
return Ok(Value::J(s0j));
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
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i < s1i { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_shr(s1i as u32);
l1i = s0i;
s0i = l1i;
s1i = 1i32;
if s0i > s1i { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
s1i = l1i;
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
l3i = s0i;
s0i = l2i;
l4i = s0i;
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s2a)?.r();
s3i = l3i;
s4i = l4i;
s5a = l0a.clone();
s5i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", "Z", &s5a)?.i();
s6i = 1i32;
rt.enter(crate::m11_library_fastutil::c10633::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i)])?;
l5a = s0a.take();
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "hasSplit", &s0a, Value::I(s1i))?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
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
s0j = l1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0j = 0i64;
return Ok(Value::J(s0j));
}
41 => {
s0j = 0i64;
l3j = s0j;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0j = l3j;
s1j = 1i64;
s0j = s0j.wrapping_add(s1j);
l3j = s0j;
s0j = l1j;
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
l1j = s0j;
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l5a = s0a.take();
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "max", "I", &s1a)?.i();
if s0i >= s1i { pc = 117; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0j = l1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 117; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l5a.clone();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "pos", &s2a, Value::I(s3i))?;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 72; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0j = l3j;
s1j = 1i64;
s0j = s0j.wrapping_add(s1j);
l3j = s0j;
s0j = l1j;
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
l1j = s0j;
pc = 72; continue 'run;
}
117 => {
s0j = l3j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "trySplit", "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator", "trySplit", "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;IIZZ)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetSpliterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet<TK;>.SetSpliterator;"), annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "POST_SPLIT_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "pos", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "max", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "c", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "mustReturnNull", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "hasSplit", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] },
    record: &[],
};
