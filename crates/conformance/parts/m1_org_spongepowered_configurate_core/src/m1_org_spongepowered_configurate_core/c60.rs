#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = Some(Obj::class("java/lang/Object"));
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addProcessor", "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
s2a = Some(Obj::class("java/lang/Object"));
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addConstraint", "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "defaultNamingScheme", descriptor: "(Lorg/spongepowered/configurate/util/NamingScheme;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addNodeResolver", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addDiscoverer", descriptor: "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addProcessor", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TA;>;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<TA;Ljava/lang/Object;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addProcessor", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;>(Ljava/lang/Class<TA;>;Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<TA;TT;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addConstraint", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TA;>;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<TA;Ljava/lang/Object;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "addConstraint", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;>(Ljava/lang/Class<TA;>;Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<TA;TT;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
