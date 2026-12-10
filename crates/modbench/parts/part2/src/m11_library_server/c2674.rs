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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2d = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "readDouble", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l1a.clone();
s3d = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "readDouble", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l1a.clone();
s4d = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "readDouble", "()D", &[Value::R(s4a.clone())])?.d();
rt.enter(crate::m11_library_server::c2675::m6, &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "x", "()D", &[Value::R(s1a.clone())])?.d();
s0a = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "writeDouble", "(D)Lio/netty/buffer/ByteBuf;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l1a.clone();
s1a = l2a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "y", "()D", &[Value::R(s1a.clone())])?.d();
s0a = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "writeDouble", "(D)Lio/netty/buffer/ByteBuf;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0a = l1a.clone();
s1a = l2a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "z", "()D", &[Value::R(s1a.clone())])?.d();
s0a = rt.invoke(Call::Virtual, "io/netty/buffer/ByteBuf", "writeDouble", "(D)Lio/netty/buffer/ByteBuf;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "io/netty/buffer/ByteBuf")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "net/minecraft/world/phys/Vec3")?;
rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3$1", "encode", "(Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "io/netty/buffer/ByteBuf")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3$1", "decode", "(Lio/netty/buffer/ByteBuf;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/world/phys/Vec3$1",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/network/codec/StreamCodec"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lio/netty/buffer/ByteBuf;)Lnet/minecraft/world/phys/Vec3;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/world/phys/Vec3;>;"), annotations: &[] },
    record: &[],
};
