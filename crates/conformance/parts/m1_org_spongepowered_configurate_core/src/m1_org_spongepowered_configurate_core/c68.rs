#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m1_org_spongepowered_configurate_core::c69::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapperImpl$Mutable",
    super_name: "org/spongepowered/configurate/objectmapping/ObjectMapperImpl",
    interfaces: &["org/spongepowered/configurate/objectmapping/ObjectMapper$Mutable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;Ljava/util/List;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/reflect/Type;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TV;>;>;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory<TI;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$load$0", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<I:Ljava/lang/Object;V:Ljava/lang/Object;>Lorg/spongepowered/configurate/objectmapping/ObjectMapperImpl<TI;TV;>;Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Mutable<TV;>;"), annotations: &[] },
    record: &[],
};
