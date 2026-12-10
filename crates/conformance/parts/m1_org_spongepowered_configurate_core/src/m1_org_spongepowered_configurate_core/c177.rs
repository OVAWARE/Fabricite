#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/CheckedConsumer",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;)V^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Ljava/util/function/Consumer;)Lorg/spongepowered/configurate/util/CheckedConsumer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/function/Consumer<TV;>;)Lorg/spongepowered/configurate/util/CheckedConsumer<TV;Ljava/lang/RuntimeException;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;E:Ljava/lang/Throwable;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
