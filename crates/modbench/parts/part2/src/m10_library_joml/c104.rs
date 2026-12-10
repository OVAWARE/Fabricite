#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1d = l3d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector2ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector2dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector2dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "x", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Vector3dc", "y", "()D", &[Value::R(s1a.clone())])?.d();
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector3fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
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
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "x", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "org/joml/Vector3ic", "y", "()I", &[Value::R(s1a.clone())])?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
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
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "get", "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "NO_UNSAFE", "Z")?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Not supported when using joml.nounsafe"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s1j = l1j;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c21::m105"), &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 28, 1i32 => 33, _ => 38 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
33 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
return Ok(Value::F(s0f));
}
38 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l1i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m64, &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector2i", "x", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2i = l1i;
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m64, &[Value::F(s1f), Value::I(s2i)]))?.i();
rt.put_field("org/joml/Vector2i", "y", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "x", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "y", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "x", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Vector2d", "x", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Virtual, "org/joml/Vector2f", "y", "()F", &[Value::R(s1a.clone())])?.f();
s1d = s1f as f64;
rt.put_field("org/joml/Vector2d", "y", &s0a, Value::D(s1d))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "get", "([FI)[F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = l2i;
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 0i32 => 28, 1i32 => 36, _ => 44 }; continue 'run;
}
28 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
pc = 52; continue 'run;
}
36 => {
s0a = l0a.clone();
s1f = l2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
pc = 52; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
52 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "position", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil", "INSTANCE", "Lorg/joml/MemUtil;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3a = l2a.clone();
rt.invoke(Call::Virtual, "org/joml/MemUtil", "put", "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "NO_UNSAFE", "Z")?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Not supported when using joml.nounsafe"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s1j = l1j;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(calcite_modkit::linked!("m10_library_joml::c21::m69"), &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
l1f = s0f;
s0a = l0a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = f32::from_bits(0xbf800000);
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = l1f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "sub", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f - s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "sub", "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f - s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
s0f = s0f - s1f;
l3f = s0f;
s0f = l3f;
s1f = l2f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m25, &[Value::F(s0f), Value::F(s1f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l3f = s0f;
s0f = l2f;
s1f = l2f;
s0f = s0f * s1f;
s1f = l3f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l2f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l3f = s0f;
s0f = l2f;
s1f = l2f;
s0f = s0f * s1f;
s1f = l3f;
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1f = l1f;
s0f = s0f - s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f - s1f;
l4f = s0f;
s0f = l3f;
s1f = l3f;
s0f = s0f * s1f;
s1f = l4f;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m13, &[Value::F(s0f)]))?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1f = l1f;
s0f = s0f - s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f - s1f;
l4f = s0f;
s0f = l3f;
s1f = l3f;
s0f = s0f * s1f;
s1f = l4f;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "normalize", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m15, &[Value::F(s0f)]))?.f();
l2f = s0f;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "normalize", "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m15, &[Value::F(s0f)]))?.f();
s1f = l1f;
s0f = s0f * s1f;
l3f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "add", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "add", "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1f = f32::from_bits(0x0);
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
rt.invoke(Call::Interface, "java/io/ObjectOutput", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "java/io/ObjectInput", "readFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "negate", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1f = -s1f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mul", "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mul", "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mul", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m81(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "div", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f / s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f / s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "div", "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = f32::from_bits(0x3f800000);
s1f = l1f;
s0f = s0f / s1f;
l3f = s0f;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "div", "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2f = l1f;
s1f = s1f / s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l2f;
s1f = s1f / s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mul", "(Lorg/joml/Matrix2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m10", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m01", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l4f = s0f;
s0a = l2a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mul", "(Lorg/joml/Matrix2dc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix2dc", "m00", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix2dc", "m10", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s2d = s2f as f64;
s1d = s1d * s2d;
s0d = s0d + s1d;
l3d = s0d;
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "org/joml/Matrix2dc", "m01", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s0d = s0d * s1d;
s1a = l1a.clone();
s1d = rt.invoke(Call::Interface, "org/joml/Matrix2dc", "m11", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s2d = s2f as f64;
s1d = s1d * s2d;
s0d = s0d + s1d;
l5d = s0d;
s0a = l2a.clone();
s1d = l3d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1d = l5d;
s1f = s1d as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mulTranspose", "(Lorg/joml/Matrix2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m00", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l3f = s0f;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m10", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix2fc", "m11", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "y", "F", &s2a)?.f();
s1f = s1f * s2f;
s0f = s0f + s1f;
l4f = s0f;
s0a = l2a.clone();
s1f = l3f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l4f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mulPosition", "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m20", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m21", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m96(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "mulDirection", "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m97(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m00", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m10", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m01", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l0a.clone();
s2f = rt.get_field("org/joml/Vector2f", "x", "F", &s2a)?.f();
s1f = s1f * s2f;
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Matrix3x2fc", "m11", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2f = l2f;
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "lerp", "(Lorg/joml/Vector2fc;FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "x", "F", &s3a)?.f();
s2f = s2f - s3f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s2f = s2f - s3f;
s3f = l2f;
s2f = s2f * s3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 31i32;
l1i = s0i;
s0i = 1i32;
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = 31i32;
s1i = l2i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/joml/Vector2f")?;
l2a = s0a.take();
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 50; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
50 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 69; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m102(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
26 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m15, &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
45 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2f = l2f;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m15, &[Value::F(s0f), Value::F(s1f), Value::F(s2f)]))?.i();
if s0i != 0 { pc = 64; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
64 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l1f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l2f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 32; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
32 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m104(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/Options", "NUMBER_FORMAT", "Ljava/text/NumberFormat;")?.r();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "toString", "(Ljava/text/NumberFormat;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m12, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m13, &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1d = s1f as f64;
s2a = l1a.clone();
s1a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m13, &[Value::D(s1d), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m106(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "fma", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m107(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "fma", "(FLorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m108(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "x", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m109(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "x", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l1f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector2f", "y", "F", &s3a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m62, &[Value::F(s1f), Value::F(s2f), Value::F(s3f)]))?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "rotate", "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m6, &[Value::F(s0f)]))?.f();
l3f = s0f;
s0f = l3f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m10, &[Value::F(s0f), Value::F(s1f)]))?.f();
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1f = l4f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l3f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f * s1f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l6f = s0f;
s0a = l2a.clone();
s1f = l5f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1f = l6f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2a = l2a.clone();
s3a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "rotateAround", "(FLorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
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
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m6, &[Value::F(s0f)]))?.f();
l4f = s0f;
s0f = l4f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m10, &[Value::F(s0f), Value::F(s1f)]))?.f();
l5f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1a = l2a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1a = l2a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f - s1f;
l7f = s0f;
s0f = l6f;
s1f = l5f;
s0f = s0f * s1f;
s1f = l7f;
s2f = l4f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l8f = s0f;
s0f = l6f;
s1f = l4f;
s0f = s0f * s1f;
s1f = l7f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l9f = s0f;
s0a = l3a.clone();
s1f = l8f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
s1f = l9f;
s2a = l2a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m114(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
let mut s3f: f32 = 0f32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s2f = l2f;
s3f = l3f;
s4a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "rotateAround", "(FFFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f), Value::F(s3f), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut l4a: Ref = None;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1f: f32 = 0f32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
    l3f = args.get(3).map_or(0f32, |value| value.f());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m6, &[Value::F(s0f)]))?.f();
l5f = s0f;
s0f = l5f;
s1f = l1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m10, &[Value::F(s0f), Value::F(s1f)]))?.f();
l6f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s1f = l2f;
s0f = s0f - s1f;
l7f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s1f = l3f;
s0f = s0f - s1f;
l8f = s0f;
s0f = l7f;
s1f = l6f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l5f;
s1f = s1f * s2f;
s0f = s0f - s1f;
l9f = s0f;
s0f = l7f;
s1f = l5f;
s0f = s0f * s1f;
s1f = l8f;
s2f = l6f;
s1f = s1f * s2f;
s0f = s0f + s1f;
l10f = s0f;
s0a = l4a.clone();
s1f = l9f;
s2f = l2f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
s1f = l10f;
s2f = l3f;
s1f = s1f + s2f;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m116(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "min", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { 1 };
if s1i >= 0 { pc = 22; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
pc = 28; continue 'run;
}
22 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
pc = 28; continue 'run;
}
28 => {
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { 1 };
if s1i >= 0 { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
pc = 59; continue 'run;
}
53 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
pc = 59; continue 'run;
}
59 => {
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "max", "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m119(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { -1 };
if s1i <= 0 { pc = 22; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
pc = 28; continue 'run;
}
22 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "x", "()F", &[Value::R(s1a.clone())])?.f();
pc = 28; continue 'run;
}
28 => {
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s2a = l1a.clone();
s2f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s2a.clone())])?.f();
s1i = if s1f > s2f { 1 } else if s1f == s2f { 0 } else if s1f < s2f { -1 } else { -1 };
if s1i <= 0 { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
pc = 59; continue 'run;
}
53 => {
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Vector2fc", "y", "()F", &[Value::R(s1a.clone())])?.f();
pc = 59; continue 'run;
}
59 => {
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m120(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
l1f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i < 0 { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m121(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
l1f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
l2f = s0f;
s0f = l1f;
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i >= 0 { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m122(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "floor", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m123(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m54, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m54, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "ceil", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m56, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m56, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m126(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "round", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m127(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m58, &[Value::F(s1f)]))?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m58, &[Value::F(s1f)]))?.i();
s1f = s1i as f32;
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m128(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "x", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m61, &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Vector2f", "y", "F", &s0a)?.f();
s0i = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m61, &[Value::F(s0f)]))?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 1i32;
pc = 25; continue 'run;
}
24 => {
s0i = 0i32;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m129(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/joml/Vector2f", "absolute", "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m130(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "x", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Vector2f", "y", "F", &s1a)?.f();
s1f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s1f)]))?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m131(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Vector2f",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Vector2fc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(FF)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector2ic;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Vector3ic;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "x", descriptor: "()F", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "y", descriptor: "()F", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(F)Lorg/joml/Vector2f;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(FF)Lorg/joml/Vector2f;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(D)Lorg/joml/Vector2f;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DD)Lorg/joml/Vector2f;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2ic;)Lorg/joml/Vector2f;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector2dc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3ic;)Lorg/joml/Vector2f;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Vector2f;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Vector2f;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Vector2f;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Vector2f;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/FloatBuffer;)Lorg/joml/Vector2f;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/FloatBuffer;)Lorg/joml/Vector2f;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromAddress", descriptor: "(J)Lorg/joml/Vector2f;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)F", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILorg/joml/Vector2i;)Lorg/joml/Vector2i;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;)Lorg/joml/Vector2d;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setComponent", descriptor: "(IF)Lorg/joml/Vector2f;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getToAddress", descriptor: "(J)Lorg/joml/Vector2fc;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "perpendicular", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FF)Lorg/joml/Vector2f;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dot", descriptor: "(Lorg/joml/Vector2fc;)F", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "angle", descriptor: "(Lorg/joml/Vector2fc;)F", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "()F", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lengthSquared", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()F", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(FF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(Lorg/joml/Vector2fc;)F", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(Lorg/joml/Vector2fc;)F", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(FF)F", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(FF)F", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(FFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "distanceSquared", descriptor: "(FFFF)F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(F)Lorg/joml/Vector2f;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize", descriptor: "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FF)Lorg/joml/Vector2f;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(F)Lorg/joml/Vector2f;", is_static: false, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FF)Lorg/joml/Vector2f;", is_static: false, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(F)Lorg/joml/Vector2f;", is_static: false, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FF)Lorg/joml/Vector2f;", is_static: false, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "div", descriptor: "(FFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix2dc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix2dc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranspose", descriptor: "(Lorg/joml/Matrix2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranspose", descriptor: "(Lorg/joml/Matrix2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix3x2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulPosition", descriptor: "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix3x2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulDirection", descriptor: "(Lorg/joml/Matrix3x2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Vector2fc;F)Lorg/joml/Vector2f;", is_static: false, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Vector2fc;FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Vector2fc;F)Z", is_static: false, code: Some(m102 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(FF)Z", is_static: false, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m104 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m106 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(FLorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m107 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m108 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(FLorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m109 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(F)Lorg/joml/Vector2f;", is_static: false, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(FLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(FLorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(FLorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(FFF)Lorg/joml/Vector2f;", is_static: false, code: Some(m114 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(FFFLorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m116 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector2fc;)Lorg/joml/Vector2f;", is_static: false, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "(Lorg/joml/Vector2fc;Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m119 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxComponent", descriptor: "()I", is_static: false, code: Some(m120 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "minComponent", descriptor: "()I", is_static: false, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m122 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m123 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceil", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m126 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "round", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m127 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: Some(m128 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "()Lorg/joml/Vector2f;", is_static: false, code: Some(m129 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "absolute", descriptor: "(Lorg/joml/Vector2f;)Lorg/joml/Vector2f;", is_static: false, code: Some(m130 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m131 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "x", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "y", descriptor: "F", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
