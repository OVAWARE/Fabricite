#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "resolvers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "discoverer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "constraints", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "processors", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "namingScheme", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "resolvers", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "discoverer", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "processors", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s1a = rt.init("org/spongepowered/configurate/objectmapping/Definition").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c50::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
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
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "constraints", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s1a = rt.init("org/spongepowered/configurate/objectmapping/Definition").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c50::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s3a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "addConstraint", "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s3a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "addProcessor", "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "addDiscoverer", "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "addNodeResolver", "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "resolvers", "Ljava/util/List;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "namingScheme", "Lorg/spongepowered/configurate/util/NamingScheme;", &s0a)?.r();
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
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "discoverer", "Ljava/util/List;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "constraints", "Ljava/util/List;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "processors", "Ljava/util/List;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultNamingScheme", descriptor: "(Lorg/spongepowered/configurate/util/NamingScheme;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addNodeResolver", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addDiscoverer", descriptor: "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addProcessor", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;>(Ljava/lang/Class<TA;>;Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<TA;TT;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addConstraint", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;>(Ljava/lang/Class<TA;>;Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<TA;TT;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addConstraint", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addProcessor", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addDiscoverer", descriptor: "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addNodeResolver", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)Ljava/util/List;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)Lorg/spongepowered/configurate/util/NamingScheme;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)Ljava/util/List;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)Ljava/util/List;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)Ljava/util/List;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "namingScheme", descriptor: "Lorg/spongepowered/configurate/util/NamingScheme;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "resolvers", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;>;"), annotations: &[] } }, FieldInfo { name: "discoverer", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;>;"), annotations: &[] } }, FieldInfo { name: "constraints", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/Definition<**+Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<**>;>;>;"), annotations: &[] } }, FieldInfo { name: "processors", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/Definition<**+Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<**>;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
