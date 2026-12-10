#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/MapFactory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "create", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
