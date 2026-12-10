#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory", "make", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m11, descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory", "make", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m9, descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory", "make", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m6, descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Setting"));
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/meta/Setting")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Setting", "nodeFromParent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "resolve", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m7, descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = None;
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
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Setting"));
s0i = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 42; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Setting"));
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/meta/Setting")?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Setting", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l2a.clone();
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "resolve", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m10, descriptor: "(Ljava/lang/String;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
42 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/NodeKey"));
s0i = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "resolve", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m12, descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("org/spongepowered/configurate/BasicConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c8::m3, &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "key", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/BasicConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "resolve", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c79::m13, descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true }, vec![]);
rt.put_static("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "SKIP_FIELD", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/meta/NodeResolver",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "resolve", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nodeKey", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keyFromSetting", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onlyWithAnnotation", descriptor: "(Ljava/lang/Class;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;"), annotations: &[] }, default: None },
        MethodInfo { name: "onlyWithSetting", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nodeFromParent", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nodeFromParent$7", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nodeFromParent$6", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onlyWithAnnotation$5", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$keyFromSetting$4", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$keyFromSetting$3", descriptor: "(Ljava/lang/String;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nodeKey$2", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$nodeKey$1", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "SKIP_FIELD", descriptor: "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
