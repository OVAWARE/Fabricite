#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "setElements", "(I[F)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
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
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "setElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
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
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 92; continue 'run; }
pc = 46; continue 'run;
}
46 => {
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
s3i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
92 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 161; continue 'run; }
pc = 112; continue 'run;
}
112 => {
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
s3i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
161 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 173; continue 'run;
}
173 => {
s0i = l6i;
s1i = l4i;
if s0i >= s1i { pc = 207; continue 'run; }
pc = 180; continue 'run;
}
180 => {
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
pc = 173; continue 'run;
}
207 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s2a = l2a.clone();
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "listIterator", "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
s1f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatUnaryOperator", "apply", "(F)F", &[Value::R(s1a.clone()), Value::F(s2f)])?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatListIterator", "set", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
pc = 7; continue 'run;
}
37 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/floats/FloatUnaryOperator"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatUnaryOperator")?;
pc = 21; continue 'run;
}
15 => {
s1a = l1a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatUnaryOperator", "apply", "(F)F", Target::Mod { code: crate::m7_library_fastutil::c5964::m55, descriptor: "(Ljava/util/function/DoubleUnaryOperator;F)F", is_static: true }, vec![Value::R(s1a.clone())]);
pc = 21; continue 'run;
}
21 => {
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "replaceAll", "(Lit/unimi/dsi/fastutil/floats/FloatUnaryOperator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/floats/FloatUnaryOperator"));
if s1i == 0 { pc = 20; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatUnaryOperator")?;
pc = 31; continue 'run;
}
20 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatUnaryOperator", "apply", "(F)F", Target::Outside { call: Call::Interface, owner: "java/util/function/Function", name: "apply", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;" }, vec![Value::R(s1a.clone())]);
pc = 31; continue 'run;
}
31 => {
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "replaceAll", "(Lit/unimi/dsi/fastutil/floats/FloatUnaryOperator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Float")?;
s1f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s1a.clone())])?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "indexOf", "(F)I", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Float")?;
s1f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s1a.clone())])?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "lastIndexOf", "(F)I", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s0f: f32 = 0f32;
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
s2a = l2a.clone();
s2f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s2a.clone())])?.f();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "set", "(IF)F", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "addAll", "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "addAll", "(ILit/unimi/dsi/fastutil/floats/FloatList;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatComparators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5910::m2, &[Value::R(s1a.clone())]))?.r();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "sort", "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "toFloatArray", "()[F", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m60, &[Value::R(s0a.clone())]))?;
pc = 23; continue 'run;
}
18 => {
s0a = l2a.clone();
s1a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m62, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "setElements", "([F)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatComparators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5910::m2, &[Value::R(s1a.clone())]))?.r();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "unstableSort", "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "toFloatArray", "()[F", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m50, &[Value::R(s0a.clone())]))?;
pc = 23; continue 'run;
}
18 => {
s0a = l2a.clone();
s1a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m52, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "setElements", "([F)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "remove", "(I)Ljava/lang/Float;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "add", "(ILjava/lang/Float;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Float")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "set", "(ILjava/lang/Float;)Ljava/lang/Float;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "get", "(I)Ljava/lang/Float;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s1d = s1f as f64;
s0d = rt.invoke(Call::Interface, "java/util/function/DoubleUnaryOperator", "applyAsDouble", "(D)D", &[Value::R(s0a.clone()), Value::D(s1d)])?.d();
s0f = rt.init("it/unimi/dsi/fastutil/SafeMath").and_then(|()| rt.enter(crate::m7_library_fastutil::c23::m8, &[Value::D(s0d)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatList",
    super_name: "java/lang/Object",
    interfaces: &["java/util/List", "java/lang/Comparable", "it/unimi/dsi/fastutil/floats/FloatCollection"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[FII)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "(II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[FII)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "([F)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[F)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[FII)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(F)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IF)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILjava/lang/Float;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IF)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceAll", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatUnaryOperator;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceAll", descriptor: "(Ljava/util/function/DoubleUnaryOperator;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceAll", descriptor: "(Ljava/util/function/UnaryOperator;)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/Float;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "(I)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(F)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(F)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Float;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Float;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeFloat", descriptor: "(I)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Ljava/lang/Float;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/lang/Float;)Ljava/lang/Float;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/floats/FloatList;)Z", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatList;)Z", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(F)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(FF)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(FFF)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "([F)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sort", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Float;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "sort", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Float;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Ljava/util/ListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$replaceAll$0", descriptor: "(Ljava/util/function/DoubleUnaryOperator;F)F", is_static: true, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/List<Ljava/lang/Float;>;Ljava/lang/Comparable<Ljava/util/List<+Ljava/lang/Float;>;>;Lit/unimi/dsi/fastutil/floats/FloatCollection;"), annotations: &[] },
    record: &[],
};
