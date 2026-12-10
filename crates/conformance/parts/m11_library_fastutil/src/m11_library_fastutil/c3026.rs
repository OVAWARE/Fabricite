#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c3060::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "innerList", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("it/unimi/dsi/fastutil/chars/CharImmutableList").and_then(|()| rt.enter(crate::m11_library_fastutil::c3028::m30, &[Value::R(s1a.clone())]))?.r();
rt.put_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 38; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = l1i;
s1a = l2a.clone();
s2i = l3i;
s1i = rt.array_load(&s1a, s2i)?.i();
if s0i != s1i { pc = 32; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
32 => {
l3i = l3i.wrapping_add(1i32);
pc = 10; continue 'run;
}
38 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
if s0i == s1i { pc = 35; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = l1i;
s1a = l2a.clone();
s2i = l3i;
s1i = rt.array_load(&s1a, s2i)?.i();
if s0i != s1i { pc = 10; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
35 => {
s0i = -1i32;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
if s0i > s1i { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 1i32;
pc = 16; continue 'run;
}
15 => {
s0i = 0i32;
pc = 16; continue 'run;
}
16 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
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
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/chars/CharArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c2948::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i <= s1i { pc = 93; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Final index "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s3a)?.i();
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" (startingIndex: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" + length: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l4i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater then list length "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
93 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 33; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/CharConsumer", "accept", "(C)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
l3i = l3i.wrapping_add(1i32);
pc = 10; continue 'run;
}
33 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s2a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOfRange", "([CII)[C", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 20; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.new_array(b'C', s0i)?;
l1a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a)?.i();
s2a = l1a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "size", "()I", &[Value::R(s4a.clone())])?.i();
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m11_library_fastutil::c3024::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList$SubListSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c3025::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
s1i = l2i;
if s0i != s1i { pc = 26; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s0a)?.i();
s1i = l3i;
if s0i != s1i { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
26 => {
s0i = l3i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
l4i = s0i;
s0i = l2i;
l5i = s0i;
pc = 47; continue 'run;
}
47 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 78; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s0i = rt.array_load(&s0a, s1i)?.i();
s1a = l1a.clone();
s2i = l5i;
l5i = l5i.wrapping_add(1i32);
s1i = rt.array_load(&s1a, s2i)?.i();
if s0i == s1i { pc = 47; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
78 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i != 0 { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
22 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/chars/CharImmutableList"));
if s0i == 0 { pc = 48; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/chars/CharImmutableList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("it/unimi/dsi/fastutil/chars/CharImmutableList").and_then(|()| rt.enter(crate::m11_library_fastutil::c3028::m30, &[Value::R(s1a.clone())]))?.r();
s2i = 0i32;
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "contentsEquals", "([CII)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
48 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList"));
if s0i == 0 { pc = 77; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s1a)?.r();
s2a = l2a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s2a)?.i();
s3a = l2a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s3a)?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "contentsEquals", "([CII)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
77 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c1833::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 30; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
s1i = l2i;
if s0i != s1i { pc = 30; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s0a)?.i();
s1i = l3i;
if s0i != s1i { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
30 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s0a)?.i();
l8i = s0i;
s0i = l2i;
l9i = s0i;
pc = 39; continue 'run;
}
39 => {
s0i = l8i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 92; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = l8i;
s1i = l3i;
if s0i >= s1i { pc = 92; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l4a.clone();
s1i = l8i;
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0a = l1a.clone();
s1i = l9i;
s0i = rt.array_load(&s0a, s1i)?.i();
l6i = s0i;
s0i = l5i;
s1i = l6i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "compare", "(CC)I", &[Value::I(s0i), Value::I(s1i)])?.i();
s1i = s0i; 
l7i = s1i;
if s0i == 0 { pc = 83; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0i = l7i;
return Ok(Value::I(s0i));
}
83 => {
l8i = l8i.wrapping_add(1i32);
l9i = l9i.wrapping_add(1i32);
pc = 39; continue 'run;
}
92 => {
s0i = l8i;
s1i = l3i;
if s0i >= s1i { pc = 102; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0i = -1i32;
pc = 116; continue 'run;
}
102 => {
s0i = l8i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 115; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0i = 1i32;
pc = 116; continue 'run;
}
115 => {
s0i = 0i32;
pc = 116; continue 'run;
}
116 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/chars/CharImmutableList"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/chars/CharImmutableList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("it/unimi/dsi/fastutil/chars/CharImmutableList").and_then(|()| rt.enter(crate::m11_library_fastutil::c3028::m30, &[Value::R(s1a.clone())]))?.r();
s2i = 0i32;
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "contentsCompareTo", "([CII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "a", "[C", &s1a)?.r();
s2a = l2a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s2a)?.i();
s3a = l2a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s3a)?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "contentsCompareTo", "([CII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
55 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c1833::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s0a = match rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "innerList", "Lit/unimi/dsi/fastutil/chars/CharImmutableList;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1i = match rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2a = l0a.clone();
s2i = match rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "to", "I", &s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = match rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList", "subList", "(II)Lit/unimi/dsi/fastutil/chars/CharList;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
l1a = s0a.take();
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/RuntimeException", "getMessage", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/InvalidObjectException", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/io/InvalidObjectException")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 16; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IndexOutOfBoundsException") { s0a = Some(thrown.0); pc = 16; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1i = l2i;
if s0i != s1i { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/chars/CharImmutableList", "EMPTY", "Lit/unimi/dsi/fastutil/chars/CharImmutableList;")?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 65; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Start index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than end index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
65 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "innerList", "Lit/unimi/dsi/fastutil/chars/CharImmutableList;", &s2a)?.r();
s3i = l1i;
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s4a)?.i();
s3i = s3i.wrapping_add(s4i);
s4i = l2i;
s5a = l0a.clone();
s5i = rt.get_field("it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "from", "I", &s5a)?.i();
s4i = s4i.wrapping_add(s5i);
rt.enter(crate::m11_library_fastutil::c3026::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "spliterator", "()Lit/unimi/dsi/fastutil/chars/CharSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "subList", "(II)Lit/unimi/dsi/fastutil/chars/CharList;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "listIterator", "(I)Lit/unimi/dsi/fastutil/chars/CharListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/util/List")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList", "compareTo", "(Ljava/util/List;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/chars/CharImmutableList$ImmutableSubList",
    super_name: "it/unimi/dsi/fastutil/chars/CharLists$ImmutableListBase",
    interfaces: &["java/util/RandomAccess", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharImmutableList;II)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getChar", descriptor: "(I)C", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(C)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(C)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[CII)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharConsumer;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCharArray", descriptor: "()[C", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([C)[C", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/chars/CharListIterator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentsEquals", descriptor: "([CII)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentsCompareTo", descriptor: "([CII)I", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/util/List;)I", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<+Ljava/lang/Character;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/chars/CharList;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(7054639518438982401)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "innerList", descriptor: "Lit/unimi/dsi/fastutil/chars/CharImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "from", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "to", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "a", descriptor: "[C", is_static: false, constant: None, meta: Meta { access: 0x90, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
