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
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", "Z", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "mustReturnNull", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s0a)?.i();
if s0i == 0 { pc = 11; continue 'run; }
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

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "mustReturnNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 66; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
66 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", &s1a, Value::I(s2i))?;
if s0i >= 0 { pc = 101; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s1i = i32::MIN;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s1a)?.i();
s1i = s1i.wrapping_neg();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
101 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 66; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s2a, Value::I(s3i))?;
s0a = rt.array_load(&s0a, s1i)?.r();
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l5a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0i = l1i;
s1i = s0i; 
l2i = s1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l1i = s0i;
pc = 23; continue 'run;
}
23 => {
s0a = l5a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = s0a.clone(); 
l4a = s1a.take();
if s0a.is_some() { pc = 39; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l5a.clone();
s1i = l2i;
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
39 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c13::m3"), &[Value::I(s0i)]))?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l3i = s0i;
s0i = l2i;
s1i = l1i;
if s0i > s1i { pc = 74; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 102; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0i = l3i;
s1i = l1i;
if s0i <= s1i { pc = 87; continue 'run; }
pc = 71; continue 'run;
}
71 => {
pc = 102; continue 'run;
}
74 => {
s0i = l2i;
s1i = l3i;
if s0i < s1i { pc = 87; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0i = l3i;
s1i = l1i;
if s0i <= s1i { pc = 87; continue 'run; }
pc = 84; continue 'run;
}
84 => {
pc = 102; continue 'run;
}
87 => {
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "mask", "I", &s1a)?.i();
s0i = s0i & s1i;
l1i = s0i;
pc = 23; continue 'run;
}
102 => {
s0i = l1i;
s1i = l2i;
if s0i >= s1i { pc = 138; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", &s0a)?.r();
if s0a.is_some() { pc = 126; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectArrayList")?;
s2a = s1a.clone(); 
s3i = 2i32;
rt.enter(crate::m7_library_fastutil::c10497::m4, &[Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", &s0a, Value::R(s1a.clone()))?;
pc = 126; continue 'run;
}
126 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", &s0a)?.r();
s1a = l5a.clone();
s2i = l1i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 138; continue 'run;
}
138 => {
s0a = l5a.clone();
s1i = l2i;
s2a = l4a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 9; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", "I", &s0a)?.i();
s1i = -1i32;
if s0i != s1i { pc = 16; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
if s0i != s1i { pc = 57; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "containsNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 104; continue 'run;
}
57 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s0a)?.i();
if s0i < 0 { pc = 75; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", "I", &s1a)?.i();
rt.enter(crate::m7_library_fastutil::c10632::m3, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 104; continue 'run;
}
75 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s2a)?.i();
s2i = s2i.wrapping_neg();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s3a = None;
s1a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectArrayList", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
104 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "mustReturnNull", "Z", &s0a)?.i();
if s0i == 0 { pc = 56; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "mustReturnNull", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", &s2a)?.r();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet", "n", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", &s0a, Value::I(s1i))?;
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s0a)?.i();
if s0i == 0 { pc = 155; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", &s1a, Value::I(s2i))?;
if s0i >= 0 { pc = 116; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l0a.clone();
s1i = i32::MIN;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "wrapped", "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s2a)?.i();
s2i = s2i.wrapping_neg();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", &s0a, Value::I(s1i))?;
pc = 56; continue 'run;
}
116 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 56; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "last", &s3a, Value::I(s4i))?;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator", "c", &s0a, Value::I(s1i))?;
pc = 56; continue 'run;
}
155 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m7_library_fastutil::c10632::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet$SetIterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "shiftKeys", descriptor: "(I)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x12, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet$1;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "pos", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "last", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "c", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "mustReturnNull", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "wrapped", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectArrayList;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lit/unimi/dsi/fastutil/objects/ObjectArrayList<TK;>;"), annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectOpenHashSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] },
    record: &[],
};
