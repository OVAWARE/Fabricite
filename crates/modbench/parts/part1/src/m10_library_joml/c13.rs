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
rt.enter(calcite_modkit::linked!("m10_library_joml::c61::m0"), &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 1i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 2i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 3i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 5i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 6i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 7i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 9i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 10i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 11i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 13i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 14i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 15i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 13i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 14i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 15i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put0", "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "putN", "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 16i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 20i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 24i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 28i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 32i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 36i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 40i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 44i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 48i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 52i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 56i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 60i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 48i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 52i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 56i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 60i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put0", "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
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
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 1i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 2i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 3i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 5i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 6i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 7i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 9i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 10i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 11i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put4x3_0", "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put4x3_N", "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 16i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 20i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 24i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 28i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 32i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 36i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 40i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 44i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put4x3_0", "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 16i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 20i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 24i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 28i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 32i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 36i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 40i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 44i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put3x4_0", "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 1i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 2i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 3i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 5i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 6i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 7i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 9i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 10i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 11i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put3x4_0", "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil$MemUtilNIO", "put3x4_N", "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 13i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 14i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 15i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 1i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 2i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 3i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 5i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 6i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 7i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 9i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 10i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 11i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 13i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 14i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 15i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m44, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 48i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 52i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 56i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 60i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 4i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 8i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 12i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 16i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 20i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 24i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 28i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 32i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 36i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 40i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 44i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 48i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 52i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 56i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = 60i32;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m47, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 20; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m46, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s2a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "w", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m119(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector4f", "w", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector3f", "z", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m130(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "x", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "put", "(II)Ljava/nio/IntBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "put", "(II)Ljava/nio/IntBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "put", "(II)Ljava/nio/IntBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m131(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "x", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putInt", "(II)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "y", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putInt", "(II)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2i = rt.get_field("org/joml/Vector3i", "z", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putInt", "(II)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m134(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m135(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 5i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 6i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 7i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 9i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 10i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 11i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 13i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 14i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 15i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 16i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 20i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 24i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 28i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 32i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 36i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 40i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 44i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 48i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 52i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 56i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 60i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 5i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 6i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 7i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 9i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 10i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 11i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 13i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 14i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 15i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m146(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 16i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 20i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 24i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 28i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 32i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 36i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 40i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 44i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 48i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 52i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 56i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2i = l2i;
s3i = 60i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m175(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m176(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector4f", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m181(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m182(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m185(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "get", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "get", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "get", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m186(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getInt", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getInt", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getInt", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m189(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "get", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m190(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "getFloat", "(I)F", &[Value::R(s1a.clone()), Value::I(s2i)])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m197(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 32, 1i32 => 87, 2i32 => 143, 3i32 => 199, _ => 255 }; continue 'run;
}
32 => {
s0i = l3i;
pc = match s0i { 0i32 => 64, 1i32 => 69, 2i32 => 74, 3i32 => 79, _ => 84 }; continue 'run;
}
64 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
69 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
74 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
79 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
84 => {
pc = 255; continue 'run;
}
87 => {
s0i = l3i;
pc = match s0i { 0i32 => 120, 1i32 => 125, 2i32 => 130, 3i32 => 135, _ => 140 }; continue 'run;
}
120 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
125 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
130 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
135 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
140 => {
pc = 255; continue 'run;
}
143 => {
s0i = l3i;
pc = match s0i { 0i32 => 176, 1i32 => 181, 2i32 => 186, 3i32 => 191, _ => 196 }; continue 'run;
}
176 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
181 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
186 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
191 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
196 => {
pc = 255; continue 'run;
}
199 => {
s0i = l3i;
pc = match s0i { 0i32 => 232, 1i32 => 237, 2i32 => 242, 3i32 => 247, _ => 252 }; continue 'run;
}
232 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
237 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
242 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
247 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
252 => {
pc = 255; continue 'run;
}
255 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m198(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4f = args.get(4).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 32, 1i32 => 95, 2i32 => 159, 3i32 => 223, _ => 287 }; continue 'run;
}
32 => {
s0i = l3i;
pc = match s0i { 0i32 => 64, 1i32 => 71, 2i32 => 78, 3i32 => 85, _ => 92 }; continue 'run;
}
64 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
71 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
78 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
85 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
92 => {
pc = 287; continue 'run;
}
95 => {
s0i = l3i;
pc = match s0i { 0i32 => 128, 1i32 => 135, 2i32 => 142, 3i32 => 149, _ => 156 }; continue 'run;
}
128 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
135 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
142 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
149 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
156 => {
pc = 287; continue 'run;
}
159 => {
s0i = l3i;
pc = match s0i { 0i32 => 192, 1i32 => 199, 2i32 => 206, 3i32 => 213, _ => 220 }; continue 'run;
}
192 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
199 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
206 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
213 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
220 => {
pc = 287; continue 'run;
}
223 => {
s0i = l3i;
pc = match s0i { 0i32 => 256, 1i32 => 263, 2i32 => 270, 3i32 => 277, _ => 284 }; continue 'run;
}
256 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
263 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
270 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
277 => {
s0a = l1a.clone();
s1f = l4f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
284 => {
pc = 287; continue 'run;
}
287 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m205(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 32, 1i32 => 53, 2i32 => 74, 3i32 => 95, _ => 116 }; continue 'run;
}
32 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s4a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s4a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
74 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s4a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
95 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l1a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s3a.clone())])?.f();
s4a = l1a.clone();
s4f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s4a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector4f", "set", "(FFFF)Lorg/joml/Vector4f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::F(s4f)])?.r();
return Ok(Value::R(s0a.clone()));
}
116 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m206(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 32, 1i32 => 62, 2i32 => 92, 3i32 => 122, _ => 152 }; continue 'run;
}
32 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "y", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "z", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "w", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "y", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "z", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "w", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
92 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "y", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "z", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "w", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
122 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "x", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "y", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "z", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Vector4f", "w", "F", &s1a)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
152 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m207(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
pc = match s0i { 0i32 => 32, 1i32 => 70, 2i32 => 108, 3i32 => 146, _ => 184 }; continue 'run;
}
32 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
70 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
108 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
146 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector4fc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::R(s0a.clone()));
}
184 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m208(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m33", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m224(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m229(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m234(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 0i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 5i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 6i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 7i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 9i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 10i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 11i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 13i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 14i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 15i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m235(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 0i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 2i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 3i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 5i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 6i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 7i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 8i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 9i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 10i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 11i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 12i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 13i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 14i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l1a.clone();
s2i = l2i;
s3i = 15i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m243(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l3i;
s2i = 0i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m00", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m01", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m02", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m03", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m10", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m12", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m13", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m20", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m21", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m22", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m23", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m30", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 13i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m31", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 14i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m32", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l2a.clone();
s1i = l3i;
s2i = 15i32;
s1i = s1i.wrapping_add(s2i);
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix4fc", "m33", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m257(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1f = f32::from_bits(0x3f800000);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x3f800000);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x3f800000);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x3f800000);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m263(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l1a.clone();
s0f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s0a.clone())])?.f();
l3f = s0f;
s0a = l1a.clone();
s1a = l2a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s0a = l2a.clone();
s1f = l3f;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m268(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m275(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m276(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m277(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 40i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 48i32;
s1i = s1i.wrapping_add(s2i);
s2j = 0i64;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putLong", "(IJ)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?.r();
s1i = l2i;
s2i = 56i32;
s1i = s1i.wrapping_add(s2i);
s2j = 4575657221408423936i64;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putLong", "(IJ)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m278(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 13i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 14i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 15i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x3f800000);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m279(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 12i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 16i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 20i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 24i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 28i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 32i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 36i32;
s1i = s1i.wrapping_add(s2i);
s2j = 0i64;
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putLong", "(IJ)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?.r();
s1i = l2i;
s2i = 44i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "putFloat", "(IF)Ljava/nio/ByteBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m280(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "w", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l4f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l5f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0a = l1a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0a = l3a.clone();
s1i = l2i;
s2f = l4f;
s3f = l5f;
s2f = s2f + s3f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l6f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2f = l9f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f + s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s2f = l10f;
s3f = l11f;
s2f = s2f - s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s2f = l8f;
s2f = -s2f;
s3f = l9f;
s2f = s2f + s3f;
s3f = l8f;
s2f = s2f - s3f;
s3f = l9f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s2f = l6f;
s3f = l7f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s3f = l5f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 6i32;
s1i = s1i.wrapping_add(s2i);
s2f = l11f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l10f;
s2f = s2f + s3f;
s3f = l11f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 7i32;
s1i = s1i.wrapping_add(s2i);
s2f = l12f;
s3f = l12f;
s2f = s2f + s3f;
s3f = l13f;
s2f = s2f - s3f;
s3f = l13f;
s2f = s2f - s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 8i32;
s1i = s1i.wrapping_add(s2i);
s2f = l7f;
s3f = l6f;
s2f = s2f - s3f;
s3f = l5f;
s2f = s2f - s3f;
s3f = l4f;
s2f = s2f + s3f;
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 9i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
s1i = l2i;
s2i = 11i32;
s1i = s1i.wrapping_add(s2i);
s2f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "put", "(IF)Ljava/nio/FloatBuffer;", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/MemUtil$MemUtilNIO",
    super_name: "org/joml/MemUtil",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3_0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3_N", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3_0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3_N", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix4x3f;Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix4x3f;Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix4x3f;Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix4x3f;Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposedN", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/FloatBuffer;)V", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposedN", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed0", descriptor: "(Lorg/joml/Matrix4f;Ljava/nio/ByteBuffer;)V", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix3f;Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put0", descriptor: "(Lorg/joml/Matrix3f;Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putN", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix3f;Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_0", descriptor: "(Lorg/joml/Matrix3f;Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4_N", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m119 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", is_static: false, code: Some(m130 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m131 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m134 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m135 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m146 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m175 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m176 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m181 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m182 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", is_static: false, code: Some(m185 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m186 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m189 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m190 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;II)F", is_static: false, code: Some(m197 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4f;IIF)Lorg/joml/Matrix4f;", is_static: false, code: Some(m198 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;II)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4d;IID)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;II)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3f;IIF)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;II)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3d;IID)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getColumn", descriptor: "(Lorg/joml/Matrix4f;ILorg/joml/Vector4f;)Lorg/joml/Vector4f;", is_static: false, code: Some(m205 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setColumn", descriptor: "(Lorg/joml/Vector4f;ILorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: Some(m206 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setColumn", descriptor: "(Lorg/joml/Vector4fc;ILorg/joml/Matrix4f;)Lorg/joml/Matrix4f;", is_static: false, code: Some(m207 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m208 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2fc;Lorg/joml/Matrix3x2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2dc;Lorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2fc;Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2dc;Lorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2fc;Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2fc;Lorg/joml/Matrix3x2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2fc;Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2dc;Lorg/joml/Matrix3d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3dc;Lorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2dc;Lorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2dc;Lorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m224 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x3", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x3", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m229 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4fc;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3fc;Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix4f;)V", is_static: false, code: Some(m234 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyTransposed", descriptor: "([FILorg/joml/Matrix4f;)V", is_static: false, code: Some(m235 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix3x2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([DILorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FILorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([DILorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4fc;[FI)V", is_static: false, code: Some(m243 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix4x3fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix3x2dc;[DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/joml/Matrix2dc;[DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x4", descriptor: "(Lorg/joml/Matrix4x3fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x4", descriptor: "(Lorg/joml/Matrix4x3dc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x4", descriptor: "(Lorg/joml/Matrix4x3dc;[DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix3x2fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy3x3", descriptor: "(Lorg/joml/Matrix3x2dc;[DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x4", descriptor: "(Lorg/joml/Matrix3x2fc;[FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy4x4", descriptor: "(Lorg/joml/Matrix3x2dc;[DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m257 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix3x2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "(Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix4f;Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m263 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix4x3f;Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix3f;Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix2f;Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix2d;Lorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix4f;)V", is_static: false, code: Some(m268 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix4x3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix3f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix3x2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix3x2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix2f;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "(Lorg/joml/Matrix2d;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m275 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m276 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m277 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m278 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4x3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m279 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4x3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m280 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
