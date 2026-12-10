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
rt.enter(crate::m11_library_fastutil::c7692::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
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
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 30; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 30; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
30 => {
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 60; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 60; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
60 => {
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 85; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
if s0i >= s1i { pc = 85; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
85 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2j = l1j;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "add", "(IJ)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
45 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2j = l2j;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "add", "(IJ)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
52 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2a = l2a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "addAll", "(ILjava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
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
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "getLong", "(I)J", &[Value::R(s0a.clone()), Value::I(s1i)])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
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
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "removeLong", "(I)J", &[Value::R(s0a.clone()), Value::I(s1i)])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2j = l2j;
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "set", "(IJ)J", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 65; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3i = l4i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
65 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "getElements", "(I[JII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s2a)?.i();
s3i = l2i;
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "removeElements", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = l2i;
s3i = l1i;
s2i = s2i.wrapping_sub(s3i);
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 64; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 64; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "addElements", "(I[JII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 56; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 56; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "setElements", "(I[JII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
45 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList$RandomAccessIter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m11_library_fastutil::c7690::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
pc = 50; continue 'run;
}
27 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList$ParentWrappingIter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s3a)?.r();
s4i = l1i;
s5a = l0a.clone();
s5i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s5a)?.i();
s4i = s4i.wrapping_add(s5i);
s3a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "listIterator", "(I)Lit/unimi/dsi/fastutil/longs/LongListIterator;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
rt.enter(crate::m11_library_fastutil::c7689::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 50; continue 'run;
}
50 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/longs/AbstractLongList$IndexBasedSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s3a)?.i();
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s4a)?.i();
rt.enter(crate::m11_library_fastutil::c7687::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 36; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_fastutil::c8853::m2, &[Value::R(s0a.clone())])?.r();
pc = 36; continue 'run;
}
36 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 56; continue 'run; }
pc = 15; continue 'run;
}
15 => {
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
56 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m11_library_fastutil::c7691::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "indexOf", "(J)I", &[Value::R(s0a.clone()), Value::J(s1j)])?.i();
l3i = s0i;
s0i = l3i;
s1i = -1i32;
if s0i != s1i { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "to", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "l", "Lit/unimi/dsi/fastutil/longs/LongList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "from", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongList", "removeLong", "(I)J", &[Value::R(s0a.clone()), Value::I(s1i)])?.j();
s0i = rt.get_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 60; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 60; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
60 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7692::m34, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c8918::m33, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "spliterator", "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "subList", "(II)Lit/unimi/dsi/fastutil/longs/LongList;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "listIterator", "(I)Lit/unimi/dsi/fastutil/longs/LongListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_fastutil::c7692::m10, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_fastutil::c7692::m9, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(crate::m11_library_fastutil::c7692::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_fastutil::c7692::m9, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c7691::m1, &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("it/unimi/dsi/fastutil/longs/AbstractLongList"));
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
rt.put_static("it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList",
    super_name: "it/unimi/dsi/fastutil/longs/AbstractLongList",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongList;II)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assertRange", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(J)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IJ)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILjava/util/Collection;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/Collection<+Ljava/lang/Long;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getLong", descriptor: "(I)J", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeLong", descriptor: "(I)J", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IJ)J", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[JII)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "(II)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[JII)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[JII)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/longs/LongListIterator;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/longs/LongSpliterator;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/longs/LongList;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rem", descriptor: "(J)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/longs/LongCollection;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/longs/LongList;)Z", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Ljava/util/ListIterator;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/longs/LongIterator;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lit/unimi/dsi/fastutil/longs/AbstractLongList$LongSubList;)Z", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-7046029254386353129)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "l", descriptor: "Lit/unimi/dsi/fastutil/longs/LongList;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: None, annotations: &[] } }, FieldInfo { name: "from", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x14, signature: None, annotations: &[] } }, FieldInfo { name: "to", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
