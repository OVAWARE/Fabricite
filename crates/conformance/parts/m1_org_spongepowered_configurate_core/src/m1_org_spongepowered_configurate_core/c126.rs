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
rt.enter(crate::m1_org_spongepowered_configurate_core::c132::m0, &[Value::R(s0a.clone())])?;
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s0a = rt.new_array(b'D', s0i)?;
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 39; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l3a.clone();
s1i = l5i;
s0d = rt.array_load(&s0a, s1i)?.d();
l6d = s0d;
s0a = l2a.clone();
s1d = l6d;
s1a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s1d)])?.r();
rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedConsumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l5i = l5i.wrapping_add(1i32);
pc = 9; continue 'run;
}
39 => {
return Ok(Value::Void);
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
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l1i;
s2a = l3a.clone();
if s2a.is_some() { pc = 10; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s2d = f64::from_bits(0x0);
pc = 23; continue 'run;
}
10 => {
s2a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "DOUBLE", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "deserialize", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Double")?;
s2d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s2a.clone())])?.d();
pc = 23; continue 'run;
}
23 => {
rt.array_store(&s0a, s1i, Value::D(s2d))?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "[D")?;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ArraySerializer$Doubles", "deserializeSingle", "(I[DLjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s1a = rt.check_cast(s1a.take(), "[D")?;
s2a = l2a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ArraySerializer$Doubles", "forEachElement", "([DLorg/spongepowered/configurate/util/CheckedConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ArraySerializer$Doubles", "createNew", "(ILjava/lang/reflect/Type;)[D", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("[D"));
rt.put_static("org/spongepowered/configurate/serialize/ArraySerializer$Doubles", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/ArraySerializer$Doubles",
    super_name: "org/spongepowered/configurate/serialize/ArraySerializer",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNew", descriptor: "(ILjava/lang/reflect/Type;)[D", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachElement", descriptor: "([DLorg/spongepowered/configurate/util/CheckedConsumer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("([DLorg/spongepowered/configurate/util/CheckedConsumer<Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/SerializationException;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "deserializeSingle", descriptor: "(I[DLjava/lang/Object;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserializeSingle", descriptor: "(ILjava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachElement", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/util/CheckedConsumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNew", descriptor: "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TYPE", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/lang/Class<[D>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lorg/spongepowered/configurate/serialize/ArraySerializer<[D>;"), annotations: &[] },
    record: &[],
};
