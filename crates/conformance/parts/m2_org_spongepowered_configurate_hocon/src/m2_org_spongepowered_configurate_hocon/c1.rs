#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c34::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m13, &[]))?.r();
rt.put_field("org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "render", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m2_org_spongepowered_configurate_hocon::c1::m6, descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "defaultOptions", "(Ljava/util/function/UnaryOperator;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.new_object("org/spongepowered/configurate/hocon/HoconConfigurationLoader")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m14, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "build", "()Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m15, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "(Ljava/util/Set;)Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "render", "Lcom/typesafe/config/ConfigRenderOptions;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder",
    super_name: "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prettyPrinting", descriptor: "(Z)Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emitComments", descriptor: "(Z)Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emitJsonCompatible", descriptor: "(Z)Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$build$0", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;)Lcom/typesafe/config/ConfigRenderOptions;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "render", descriptor: "Lcom/typesafe/config/ConfigRenderOptions;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder<Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader;>;"), annotations: &[] },
    record: &[],
};
