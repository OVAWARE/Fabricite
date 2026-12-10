#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = rt.get_static("com/typesafe/config/impl/BadMap", "emptyEntries", "[Lcom/typesafe/config/impl/BadMap$Entry;")?.r();
rt.enter(crate::m0_com_typesafe_config::c52::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/typesafe/config/impl/BadMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/BadMap", "entries", &s0a, Value::R(s1a.clone()))?;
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/BadMap", "size", "I", &s0a)?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0i = l3i;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 32; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = l3i;
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s0i = rt.init("com/typesafe/config/impl/BadMap").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c52::m7, &[Value::I(s0i)]))?.i();
s0a = rt.new_ref_array("com/typesafe/config/impl/BadMap$Entry", s0i)?;
l4a = s0a.take();
pc = 42; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("com/typesafe/config/impl/BadMap$Entry", s0i)?;
l4a = s0a.take();
pc = 42; continue 'run;
}
42 => {
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 72; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
s1i = 0i32;
s2a = l4a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s4a)?.r();
s4i = rt.array_length(&s4a)?;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 81; continue 'run;
}
72 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
s1a = l4a.clone();
rt.init("com/typesafe/config/impl/BadMap").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c52::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 81; continue 'run;
}
81 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
l5i = s0i;
s0a = l4a.clone();
s1i = l5i;
s2a = l1a.clone();
s3a = l2a.clone();
rt.init("com/typesafe/config/impl/BadMap").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c52::m3, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
s0a = rt.new_object("com/typesafe/config/impl/BadMap")?;
s1a = s0a.clone(); 
s2i = l3i;
s3a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c52::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
s0i = rt.irem(s0i, s1i)?;
l4i = s0i;
s0a = l0a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1i = l4i;
s2a = rt.new_object("com/typesafe/config/impl/BadMap$Entry")?;
s3a = s2a.clone(); 
s4i = l1i;
s5a = l2a.clone();
s6a = l3a.clone();
s7a = l5a.clone();
rt.enter(crate::m0_com_typesafe_config::c51::m0, &[Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "hash", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
s0i = rt.irem(s0i, s1i)?;
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "next", "Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1i = l2i;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 53; continue 'run;
}
30 => {
s0a = l0a.clone();
s1i = l2i;
s2a = rt.new_object("com/typesafe/config/impl/BadMap$Entry")?;
s3a = s2a.clone(); 
s4a = l1a.clone();
s4i = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "hash", "I", &s4a)?.i();
s5a = l1a.clone();
s5a = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "key", "Ljava/lang/Object;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "value", "Ljava/lang/Object;", &s6a)?.r();
s7a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c51::m0, &[Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 53; continue 'run;
}
53 => {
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 8; continue 'run;
}
8 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 47; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 41; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s1a = l5a.clone();
rt.init("com/typesafe/config/impl/BadMap").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c52::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l5a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap$Entry", "next", "Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
l5a = s0a.take();
pc = 20; continue 'run;
}
41 => {
l4i = l4i.wrapping_add(1i32);
pc = 8; continue 'run;
}
47 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/Math", "abs", "(I)I", &[Value::I(s0i)])?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
s0i = rt.irem(s0i, s1i)?;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/BadMap", "entries", "[Lcom/typesafe/config/impl/BadMap$Entry;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
41 => {
s0a = l4a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/BadMap$Entry", "find", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/BadMap", "primes", "[I")?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 34; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s1i = l3i;
s0i = rt.array_load(&s0a, s1i)?.i();
l4i = s0i;
s0i = l4i;
s1i = l0i;
if s0i <= s1i { pc = 28; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = l4i;
return Ok(Value::I(s0i));
}
28 => {
l3i = l3i.wrapping_add(1i32);
pc = 9; continue 'run;
}
34 => {
s0a = rt.get_static("com/typesafe/config/impl/BadMap", "primes", "[I")?.r();
s1a = rt.get_static("com/typesafe/config/impl/BadMap", "primes", "[I")?.r();
s1i = rt.array_length(&s1a)?;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/BadMap$Entry", s0i)?;
rt.put_static("com/typesafe/config/impl/BadMap", "emptyEntries", Value::R(s0a.clone()))?;
s0i = 174i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 11i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 17i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 23i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 29i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 31i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 37i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 41i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 43i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 47i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 53i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 59i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 61i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 67i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 71i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3i = 73i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 17i32;
s3i = 79i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 18i32;
s3i = 83i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 19i32;
s3i = 89i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 20i32;
s3i = 97i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 21i32;
s3i = 101i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 22i32;
s3i = 103i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 23i32;
s3i = 107i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 24i32;
s3i = 109i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 25i32;
s3i = 113i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 26i32;
s3i = 127i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 27i32;
s3i = 131i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 28i32;
s3i = 137i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 29i32;
s3i = 139i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 30i32;
s3i = 149i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 31i32;
s3i = 151i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 32i32;
s3i = 157i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 33i32;
s3i = 163i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 34i32;
s3i = 167i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 35i32;
s3i = 173i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 36i32;
s3i = 179i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 37i32;
s3i = 181i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 38i32;
s3i = 191i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 39i32;
s3i = 193i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 40i32;
s3i = 197i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 41i32;
s3i = 199i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 42i32;
s3i = 211i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 43i32;
s3i = 223i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 44i32;
s3i = 227i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 45i32;
s3i = 229i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 46i32;
s3i = 233i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 47i32;
s3i = 239i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 48i32;
s3i = 241i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 49i32;
s3i = 251i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 50i32;
s3i = 257i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 51i32;
s3i = 263i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 52i32;
s3i = 269i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 53i32;
s3i = 271i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 54i32;
s3i = 277i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 55i32;
s3i = 281i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 56i32;
s3i = 283i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 57i32;
s3i = 293i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 58i32;
s3i = 307i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 59i32;
s3i = 311i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 60i32;
s3i = 313i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 61i32;
s3i = 317i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 62i32;
s3i = 331i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 63i32;
s3i = 337i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 64i32;
s3i = 347i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 65i32;
s3i = 349i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 66i32;
s3i = 353i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 67i32;
s3i = 359i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 68i32;
s3i = 367i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 69i32;
s3i = 373i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 70i32;
s3i = 379i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 71i32;
s3i = 383i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 72i32;
s3i = 389i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 73i32;
s3i = 397i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 74i32;
s3i = 401i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 75i32;
s3i = 409i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 76i32;
s3i = 419i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 77i32;
s3i = 421i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 78i32;
s3i = 431i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 79i32;
s3i = 433i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 80i32;
s3i = 439i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 81i32;
s3i = 443i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 82i32;
s3i = 449i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 83i32;
s3i = 457i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 84i32;
s3i = 461i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 85i32;
s3i = 463i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 86i32;
s3i = 467i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 87i32;
s3i = 479i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 88i32;
s3i = 487i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 89i32;
s3i = 491i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 90i32;
s3i = 499i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 91i32;
s3i = 503i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 92i32;
s3i = 509i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 93i32;
s3i = 521i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 94i32;
s3i = 523i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 95i32;
s3i = 541i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 96i32;
s3i = 547i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 97i32;
s3i = 557i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 98i32;
s3i = 563i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 99i32;
s3i = 569i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 100i32;
s3i = 571i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 101i32;
s3i = 577i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 102i32;
s3i = 587i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 103i32;
s3i = 593i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 104i32;
s3i = 599i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 105i32;
s3i = 601i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 106i32;
s3i = 607i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 107i32;
s3i = 613i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 108i32;
s3i = 617i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 109i32;
s3i = 619i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 110i32;
s3i = 631i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 111i32;
s3i = 641i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 112i32;
s3i = 643i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 113i32;
s3i = 647i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 114i32;
s3i = 653i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 115i32;
s3i = 659i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 116i32;
s3i = 661i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 117i32;
s3i = 673i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 118i32;
s3i = 677i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 119i32;
s3i = 683i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 120i32;
s3i = 691i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 121i32;
s3i = 701i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 122i32;
s3i = 709i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 123i32;
s3i = 719i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 124i32;
s3i = 727i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 125i32;
s3i = 733i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 126i32;
s3i = 739i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 127i32;
s3i = 743i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 128i32;
s3i = 751i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 129i32;
s3i = 757i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 130i32;
s3i = 761i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 131i32;
s3i = 769i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 132i32;
s3i = 773i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 133i32;
s3i = 787i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 134i32;
s3i = 797i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 135i32;
s3i = 809i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 136i32;
s3i = 811i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 137i32;
s3i = 821i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 138i32;
s3i = 823i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 139i32;
s3i = 827i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 140i32;
s3i = 829i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 141i32;
s3i = 839i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 142i32;
s3i = 853i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 143i32;
s3i = 857i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 144i32;
s3i = 859i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 145i32;
s3i = 863i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 146i32;
s3i = 877i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 147i32;
s3i = 881i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 148i32;
s3i = 883i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 149i32;
s3i = 887i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 150i32;
s3i = 907i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 151i32;
s3i = 911i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 152i32;
s3i = 919i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 153i32;
s3i = 929i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 154i32;
s3i = 937i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 155i32;
s3i = 941i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 156i32;
s3i = 947i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 157i32;
s3i = 953i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 158i32;
s3i = 967i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 159i32;
s3i = 971i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 160i32;
s3i = 977i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 161i32;
s3i = 983i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 162i32;
s3i = 991i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 163i32;
s3i = 997i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 164i32;
s3i = 1009i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 165i32;
s3i = 2053i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 166i32;
s3i = 3079i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 167i32;
s3i = 4057i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 168i32;
s3i = 7103i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 169i32;
s3i = 10949i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 170i32;
s3i = 16069i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 171i32;
s3i = 32609i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 172i32;
s3i = 65867i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 173i32;
s3i = 104729i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/typesafe/config/impl/BadMap", "primes", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/BadMap",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I[Lcom/typesafe/config/impl/BadMap$Entry;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyingPut", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/typesafe/config/impl/BadMap;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TK;TV;)Lcom/typesafe/config/impl/BadMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "store", descriptor: "([Lcom/typesafe/config/impl/BadMap$Entry;ILjava/lang/Object;Ljava/lang/Object;)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Lcom/typesafe/config/impl/BadMap$Entry;ITK;TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "store", descriptor: "([Lcom/typesafe/config/impl/BadMap$Entry;Lcom/typesafe/config/impl/BadMap$Entry;)V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rehash", descriptor: "([Lcom/typesafe/config/impl/BadMap$Entry;[Lcom/typesafe/config/impl/BadMap$Entry;)V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TK;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "nextPrime", descriptor: "(I)I", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "entries", descriptor: "[Lcom/typesafe/config/impl/BadMap$Entry;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "emptyEntries", descriptor: "[Lcom/typesafe/config/impl/BadMap$Entry;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "primes", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
