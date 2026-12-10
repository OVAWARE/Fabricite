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
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", &s0a, Value::I(s1i))?;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
let mut s8i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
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
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s3a)?.r();
s3a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s3a)?.r();
s4a = l0a.clone();
s5a = l0a.clone();
s6a = s5a.clone(); 
s6i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s6a)?.i();
s7i = s6i; s6a = s5a.clone(); s5i = s7i; 
s8i = 1i32;
s7i = s7i.wrapping_add(s8i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", &s6a, Value::I(s7i))?;
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", &s5a, Value::I(s6i))?;
rt.enter(crate::m11_library_fastutil::c10158::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "entry", &s1a, Value::R(s2a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", "I", &s0a)?.i();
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
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s1a, Value::I(s2i))?;
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", &s2a, Value::I(s3i))?;
s0i = s0i.wrapping_sub(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s3a)?.i();
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s3a)?.i();
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "entry", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry;", &s0a)?.r();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry", "index", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 31; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Argument must be nonnegative: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s2a)?.i();
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l1i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", &s0a, Value::I(s1i))?;
s0i = l1i;
if s0i == 0 { pc = 75; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", &s0a, Value::I(s1i))?;
pc = 75; continue 'run;
}
75 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
let mut s8i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l2i = s0i;
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s0a)?.i();
s1i = l2i;
if s0i >= s1i { pc = 66; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", &s3a)?.r();
s3a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s3a)?.r();
s4a = l0a.clone();
s5a = l0a.clone();
s6a = s5a.clone(); 
s6i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "I", &s6a)?.i();
s7i = s6i; s6a = s5a.clone(); s5i = s7i; 
s8i = 1i32;
s7i = s7i.wrapping_add(s8i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", &s6a, Value::I(s7i))?;
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "curr", &s5a, Value::I(s6i))?;
rt.enter(crate::m11_library_fastutil::c10158::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "entry", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "entry", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry;", &s1a)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 11; continue 'run;
}
66 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1", "next", "()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet$1",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(I)I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "entry", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$MapEntry;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap<TK;TV;>.MapEntry;"), annotations: &[] } }, FieldInfo { name: "curr", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "next", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$1", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectIterator<Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;"), annotations: &[] },
    record: &[],
};
