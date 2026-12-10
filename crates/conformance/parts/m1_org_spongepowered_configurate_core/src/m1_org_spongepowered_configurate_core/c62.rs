#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapper$Mutable",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/ObjectMapper"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "load", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/ObjectMapper<TV;>;"), annotations: &[] },
    record: &[],
};
