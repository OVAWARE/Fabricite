#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4733::m0, &[Value::R(s0a.clone())])?;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 88; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
88 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i < s1i { pc = 88; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than or equal to list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
88 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2f = l1f;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
s0i = 1i32;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatCollection"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "it/unimi/dsi/fastutil/floats/FloatCollection")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "addAll", "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
17 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1i = l1i;
l1i = l1i.wrapping_add(1i32);
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
pc = 37; continue 'run;
}
69 => {
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "addAll", "(ILjava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/AbstractFloatList$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s4i = l1i;
rt.enter(crate::m7_library_fastutil::c4736::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "indexOf", "(F)I", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
if s0i < 0 { pc = 12; continue 'run; }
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
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 5; continue 'run;
}
5 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l3f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i != s1i { pc = 5; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "previousIndex", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
39 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l2a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "previousFloat", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l3f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i != s1i { pc = 9; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextIndex", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
43 => {
s0i = -1i32;
return Ok(Value::I(s0i));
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
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 27; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = l2i;
l2i = l2i.wrapping_add(1i32);
s1i = l1i;
if s0i >= s1i { pc = 44; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
pc = 10; continue 'run;
}
27 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
s1i = l1i;
if s0i == s1i { pc = 44; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s1i = l2i;
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
pc = 27; continue 'run;
}
44 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 56; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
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
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatRandomAccessSubList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m7_library_fastutil::c4737::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 86; continue 'run;
}
76 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m7_library_fastutil::c4740::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 86; continue 'run;
}
86 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 39; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 36; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
l2i = l2i.wrapping_add(1i32);
pc = 14; continue 'run;
}
36 => {
pc = 44; continue 'run;
}
39 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m7_library_fastutil::c5940::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 44; continue 'run;
}
44 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l4i;
if s0i >= 0 { pc = 62; continue 'run; }
pc = 21; continue 'run;
}
21 => {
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
62 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 86; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l3a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
s0a = l3a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 62; continue 'run;
}
86 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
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
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 44; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 75; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1i = l1i;
l1i = l1i.wrapping_add(1i32);
s2a = l2a.clone();
s3i = l3i;
l3i = l3i.wrapping_add(1i32);
s2f = rt.array_load(&s2a, s3i)?.f();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
pc = 19; continue 'run;
}
44 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
pc = 51; continue 'run;
}
51 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 75; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l5a.clone();
s1a = l2a.clone();
s2i = l3i;
l3i = l3i.wrapping_add(1i32);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "add", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
pc = 51; continue 'run;
}
75 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s3i = 0i32;
s4a = l2a.clone();
s4i = rt.array_length(&s4a)?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "addElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 70; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 109; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = l1i;
l5i = s0i;
pc = 80; continue 'run;
}
80 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 106; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l0a.clone();
s3i = l5i;
l5i = l5i.wrapping_add(1i32);
s2f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getFloat", "(I)F", &[Value::R(s2a.clone()), Value::I(s3i)])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 80; continue 'run;
}
106 => {
pc = 140; continue 'run;
}
109 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
pc = 116; continue 'run;
}
116 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 140; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l5a.clone();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 116; continue 'run;
}
140 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 70; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 111; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = 0i32;
l5i = s0i;
pc = 80; continue 'run;
}
80 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 108; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l0a.clone();
s1i = l5i;
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l5i;
s4i = l3i;
s3i = s3i.wrapping_add(s4i);
s2f = rt.array_load(&s2a, s3i)?.f();
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "set", "(IF)F", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.f();
l5i = l5i.wrapping_add(1i32);
pc = 80; continue 'run;
}
108 => {
pc = 155; continue 'run;
}
111 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 121; continue 'run;
}
121 => {
s0i = l6i;
s1i = l4i;
if s0i >= s1i { pc = 155; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l5a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
s0a = l5a.clone();
s1a = l2a.clone();
s2i = l3i;
s3i = l6i;
l6i = l6i.wrapping_add(1i32);
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "set", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
pc = 121; continue 'run;
}
155 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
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
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "removeElements", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0i = 1i32;
l2i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 12; continue 'run;
}
12 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 41; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1f = l4f;
s1i = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(crate::m7_library_fastutil::c13::m7, &[Value::F(s1f)]))?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
pc = 12; continue 'run;
}
41 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatList"));
if s0i == 0 { pc = 91; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatList")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 62; continue 'run;
}
62 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 89; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l4a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l5a.clone();
s1f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s1a.clone())])?.f();
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i == 0 { pc = 62; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
89 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
91 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "()Ljava/util/ListIterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 105; continue 'run;
}
105 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 134; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 105; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
134 => {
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
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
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
s0i = 0i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatList"));
if s0i == 0 { pc = 107; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatList")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 79; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 79; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l2a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
l5f = s0f;
s0a = l3a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
l6f = s0f;
s0f = l5f;
s1f = l6f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
s1i = s0i; 
l4i = s1i;
if s0i == 0 { pc = 29; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = l4i;
return Ok(Value::I(s0i));
}
79 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 92; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0i = -1i32;
pc = 106; continue 'run;
}
92 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 105; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0i = 1i32;
pc = 106; continue 'run;
}
105 => {
s0i = 0i32;
pc = 106; continue 'run;
}
106 => {
return Ok(Value::I(s0i));
}
107 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "()Ljava/util/ListIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 119; continue 'run;
}
119 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 166; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 166; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = s0i; 
l4i = s1i;
if s0i == 0 { pc = 119; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0i = l4i;
return Ok(Value::I(s0i));
}
166 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 179; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0i = -1i32;
pc = 193; continue 'run;
}
179 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 192; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0i = 1i32;
pc = 193; continue 'run;
}
192 => {
s0i = 0i32;
pc = 193; continue 'run;
}
193 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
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
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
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
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = l1i;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "indexOf", "(F)I", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
l2i = s0i;
s0i = l2i;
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
s1i = l2i;
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "EMPTY_ARRAY", "[F")?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0i = l1i;
s0a = rt.new_array(b'F', s0i)?;
l2a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l2a.clone();
s3i = 0i32;
s4i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l2i;
if s0i >= s1i { pc = 17; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l1a = s0a.take();
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l1a.clone();
s3i = 0i32;
s4i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1i = l1i;
l1i = l1i.wrapping_add(1i32);
s2a = l3a.clone();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
pc = 20; continue 'run;
}
46 => {
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "addAll", "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4f: f32 = 0f32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = 1i32;
l5i = s0i;
s0a = l1a.clone();
s1a = Some(rt.intern("["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 74; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0i = l5i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 0i32;
l5i = s0i;
pc = 53; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 53; continue 'run;
}
53 => {
s0a = l2a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
l4f = s0f;
s0a = l1a.clone();
s1f = l4f;
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(F)Ljava/lang/String;", &[Value::F(s1f)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
74 => {
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "subList", "(II)Lit/unimi/dsi/fastutil/floats/FloatList;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList", "compareTo", "(Ljava/util/List;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/AbstractFloatList",
    super_name: "it/unimi/dsi/fastutil/floats/AbstractFloatCollection",
    interfaces: &["it/unimi/dsi/fastutil/floats/FloatList", "it/unimi/dsi/fastutil/floats/FloatStack"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureIndex", descriptor: "(I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureRestrictedIndex", descriptor: "(I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IF)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(F)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeFloat", descriptor: "(I)F", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IF)F", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILjava/util/Collection;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/Collection<+Ljava/lang/Float;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+Ljava/lang/Float;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(F)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(F)I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(F)I", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "(I)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "(II)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[FII)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[F)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[FII)V", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[FII)V", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/util/List;)I", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<+Ljava/lang/Float;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "push", descriptor: "(F)V", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "popFloat", descriptor: "()F", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "topFloat", descriptor: "()F", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peekFloat", descriptor: "(I)F", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rem", descriptor: "(F)Z", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toFloatArray", descriptor: "()[F", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([F)[F", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatCollection;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Ljava/util/ListIterator;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
