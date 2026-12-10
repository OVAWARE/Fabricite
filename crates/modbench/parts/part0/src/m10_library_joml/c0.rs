#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m00", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m01", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m02", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m10", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m11", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m12", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m20", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m21", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m22", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m30", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m31", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = l1d;
rt.put_field("org/joml/Matrix4x3d", "m32", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "rotation", "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m262(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10d: f64 = 0f64;
let mut l12d: f64 = 0f64;
let mut l14d: f64 = 0f64;
let mut l16d: f64 = 0f64;
let mut l18d: f64 = 0f64;
let mut l1a: Ref = None;
let mut l20d: f64 = 0f64;
let mut l22d: f64 = 0f64;
let mut l24d: f64 = 0f64;
let mut l26d: f64 = 0f64;
let mut l28d: f64 = 0f64;
let mut l2d: f64 = 0f64;
let mut l30d: f64 = 0f64;
let mut l32d: f64 = 0f64;
let mut l4d: f64 = 0f64;
let mut l6d: f64 = 0f64;
let mut l8d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l2d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l4d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l6d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l8d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l10d = s0d;
s0d = l10d;
s1d = l10d;
s0d = s0d + s1d;
l12d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l14d = s0d;
s0d = l14d;
s1d = l14d;
s0d = s0d + s1d;
l16d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l18d = s0d;
s0d = l18d;
s1d = l18d;
s0d = s0d + s1d;
l20d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l22d = s0d;
s0d = l22d;
s1d = l22d;
s0d = s0d + s1d;
l24d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "y", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "z", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l26d = s0d;
s0d = l26d;
s1d = l26d;
s0d = s0d + s1d;
l28d = s0d;
s0a = l1a.clone();
s0f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "x", "()F", &[Value::R(s0a.clone())])?.f();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "org/joml/Quaternionfc", "w", "()F", &[Value::R(s1a.clone())])?.f();
s0f = s0f * s1f;
s0d = s0f as f64;
l30d = s0d;
s0d = l30d;
s1d = l30d;
s0d = s0d + s1d;
l32d = s0d;
s0a = l0a.clone();
s1d = l2d;
s2d = l4d;
s1d = s1d + s2d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l6d;
s1d = s1d - s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m00", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l16d;
s2d = l12d;
s1d = s1d + s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m01", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l20d;
s2d = l24d;
s1d = s1d - s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m02", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l16d;
s2d = l12d;
s1d = s1d - s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m10", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l6d;
s2d = l8d;
s1d = s1d - s2d;
s2d = l2d;
s1d = s1d + s2d;
s2d = l4d;
s1d = s1d - s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m11", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l28d;
s2d = l32d;
s1d = s1d + s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m12", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l24d;
s2d = l20d;
s1d = s1d + s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m20", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l28d;
s2d = l32d;
s1d = s1d - s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m21", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = l8d;
s2d = l6d;
s1d = s1d - s2d;
s2d = l4d;
s1d = s1d - s2d;
s2d = l2d;
s1d = s1d + s2d;
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m22", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m30", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m31", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4x3d", "_m32", "(D)Lorg/joml/Matrix4x3d;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l0a.clone();
s1i = 16i32;
rt.put_field("org/joml/Matrix4x3d", "properties", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Matrix4x3d",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Externalizable", "java/lang/Cloneable", "org/joml/Matrix4x3dc"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix4x3dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix4x3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix3dc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/joml/Matrix3fc;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(DDDDDDDDDDDD)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([D)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([DI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FI)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assume", descriptor: "(I)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "determineProperties", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "properties", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m00", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m01", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m02", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m10", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m11", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m12", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m20", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m21", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m22", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m30", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m31", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m32", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_properties", descriptor: "(I)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m00", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m01", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m02", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m10", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m11", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m12", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m20", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m21", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m22", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m30", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m31", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "_m32", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m00", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m01", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m02", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m10", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m11", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m12", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m20", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m21", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m22", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m30", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m31", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "m32", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set3x3", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulGeneric", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulGeneric", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranslation", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulTranslation", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulOrtho", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulOrtho", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul3x3", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mul3x3", descriptor: "(DDDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3dc;D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3dc;DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3fc;D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fma", descriptor: "(Lorg/joml/Matrix4x3fc;DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sub", descriptor: "(Lorg/joml/Matrix4x3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulComponentWise", descriptor: "(Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mulComponentWise", descriptor: "(Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(DDDDDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([DI)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([FI)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "([F)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/DoubleBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/FloatBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/DoubleBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/FloatBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFloats", descriptor: "(Ljava/nio/ByteBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFloats", descriptor: "(ILjava/nio/ByteBuffer;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFromAddress", descriptor: "(J)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTransposedFromAddress", descriptor: "(J)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "determinant", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertGeneric", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrthonormal", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrtho", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invertOrtho", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transpose3x3", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translation", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translation", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translation", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTranslation", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTranslation", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTranslation", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getScale", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/text/NumberFormat;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnnormalizedRotation", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNormalizedRotation", descriptor: "(Lorg/joml/Quaternionf;)Lorg/joml/Quaternionf;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnnormalizedRotation", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNormalizedRotation", descriptor: "(Lorg/joml/Quaterniond;)Lorg/joml/Quaterniond;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloats", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloats", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getToAddress", descriptor: "(J)Lorg/joml/Matrix4x3dc;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposedToAddress", descriptor: "(J)Lorg/joml/Matrix4x3dc;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([DI)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([D)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([FI)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([F)[F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([DI)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "([D)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(Ljava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(ILjava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get4x4", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Ljava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(ILjava/nio/DoubleBuffer;)Ljava/nio/DoubleBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Ljava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(ILjava/nio/FloatBuffer;)Ljava/nio/FloatBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposedFloats", descriptor: "(Ljava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposedFloats", descriptor: "(ILjava/nio/ByteBuffer;)Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "([DI)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "([D)[D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zero", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaling", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationInternal", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationX", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationY", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZ", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationXYZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationZYX", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationYXZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationXYZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationZYX", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRotationYXZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(DLorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(DLorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPosition", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformPosition", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformDirection", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformDirection", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set3x3", descriptor: "(Lorg/joml/Matrix3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set3x3", descriptor: "(Lorg/joml/Matrix3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleGeneric", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scale", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleXY", descriptor: "(DDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleXY", descriptor: "(DD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleAround", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleLocal", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scaleLocal", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGeneric", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGenericInternal", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslation", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslationInternal", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(Lorg/joml/Quaterniondc;DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAroundAffine", descriptor: "(Lorg/joml/Quaterniondc;DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateAround", descriptor: "(Lorg/joml/Quaterniondc;DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationAround", descriptor: "(Lorg/joml/Quaterniondc;DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalInternal", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalX", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalY", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocalZ", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateGeneric", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translateLocal", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXInternal", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateX", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYInternal", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateY", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZInternal", descriptor: "(DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZ", descriptor: "(D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZ", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateXYZInternal", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYX", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateZYXInternal", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(DDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZ", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateYXZInternal", descriptor: "(DDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotation", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", is_static: false, code: Some(m262 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScale", descriptor: "(DDDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScale", descriptor: "(Lorg/joml/Vector3fc;Lorg/joml/Quaternionfc;Lorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScale", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Quaterniondc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScaleMul", descriptor: "(DDDDDDDDDDLorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateScaleMul", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Quaterniondc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(DDDLorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(DDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotate", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateMul", descriptor: "(DDDLorg/joml/Quaternionfc;Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateMul", descriptor: "(DDDDDDDLorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateInvert", descriptor: "(DDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateInvert", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGeneric", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateGeneric", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslation", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTranslation", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaterniondc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaternionfc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateLocal", descriptor: "(Lorg/joml/Quaternionfc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4f;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4f;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Lorg/joml/AxisAngle4d;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DLorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DLorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DLorg/joml/Vector3fc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(DLorg/joml/Vector3fc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRow", descriptor: "(ILorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setRow", descriptor: "(ILorg/joml/Vector4dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getColumn", descriptor: "(ILorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setColumn", descriptor: "(ILorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalOrthonormal", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalGeneric", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normal", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalOrthonormal", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalGeneric", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cofactor3x3", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalize3x3", descriptor: "(Lorg/joml/Matrix3d;)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflect", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "(Lorg/joml/Quaterniondc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(DDDDDDZLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(DDDDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(DDDDDDZLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(DDDDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoLH", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho", descriptor: "(DDDDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoLH", descriptor: "(DDDDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoLH", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(DDDDZLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(DDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetric", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(DDDDZLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(DDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orthoSymmetricLH", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetric", descriptor: "(DDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetric", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetricLH", descriptor: "(DDDDZ)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrthoSymmetricLH", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2D", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2D", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2DLH", descriptor: "(DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ortho2DLH", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho2D", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOrtho2DLH", descriptor: "(DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAlong", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAlong", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAlong", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAt", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAt", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(DDDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtGeneric", descriptor: "(DDDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAt", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAtLH", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLookAtLH", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(DDDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLHGeneric", descriptor: "(DDDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookAtLH", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "frustumPlane", descriptor: "(ILorg/joml/Vector4d;)Lorg/joml/Vector4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "positiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizedPositiveY", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4dc;DDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4dc;DDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(DDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(DDDDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(Lorg/joml/Vector4dc;Lorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(DDDDLorg/joml/Matrix4x3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shadow", descriptor: "(DDDDLorg/joml/Matrix4x3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardCylindrical", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardSpherical", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "billboardSpherical", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lorg/joml/Matrix4x3dc;D)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pick", descriptor: "(DDDD[ILorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pick", descriptor: "(DDDD[I)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(DLorg/joml/Vector3dc;DDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arcball", descriptor: "(DLorg/joml/Vector3dc;DD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformAab", descriptor: "(DDDDDDLorg/joml/Vector3d;Lorg/joml/Vector3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformAab", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3d;Lorg/joml/Vector3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Matrix4x3dc;D)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lerp", descriptor: "(Lorg/joml/Matrix4x3dc;DLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotateTowards", descriptor: "(DDDDDDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTowards", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotationTowards", descriptor: "(DDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateTowards", descriptor: "(Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;Lorg/joml/Vector3dc;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translationRotateTowards", descriptor: "(DDDDDDDDD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesZYX", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesXYZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEulerAnglesYXZ", descriptor: "(Lorg/joml/Vector3d;)Lorg/joml/Vector3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "obliqueZ", descriptor: "(DD)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "obliqueZ", descriptor: "(DDLorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXZnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnYnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnYnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapXnZnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYXnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYZnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnXnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapYnZnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZXnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZYnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnXnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapZnYnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXYnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXYnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXZnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnYnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnXnZnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYXnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYZnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXnZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnXnZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnYnZnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZXnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZYnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXnY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnXnY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYnX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapnZnYnX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateX", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateX", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateY", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateY", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateZ", descriptor: "()Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negateZ", descriptor: "(Lorg/joml/Matrix4x3d;)Lorg/joml/Matrix4x3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFinite", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(96)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "m00", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m01", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m02", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m10", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m11", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m12", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m20", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m21", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m22", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m30", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m31", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "m32", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "properties", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
