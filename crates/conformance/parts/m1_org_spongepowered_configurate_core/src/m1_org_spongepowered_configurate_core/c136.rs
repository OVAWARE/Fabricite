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
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "copy", "()Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.init("org/spongepowered/configurate/BasicConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c8::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ConfigurationNodeSerializer", "emptyValue", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ConfigurationNodeSerializer", "serialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ConfigurationNodeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = Some(Obj::class("org/spongepowered/configurate/ConfigurationNode"));
rt.put_static("org/spongepowered/configurate/serialize/ConfigurationNodeSerializer", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/ConfigurationNodeSerializer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/serialize/TypeSerializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TYPE", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/lang/Class<Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/TypeSerializer<Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] },
    record: &[],
};
