#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "complete", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;TI;)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<I:Ljava/lang/Object;>Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<TI;>;"), annotations: &[] },
    record: &[],
};
