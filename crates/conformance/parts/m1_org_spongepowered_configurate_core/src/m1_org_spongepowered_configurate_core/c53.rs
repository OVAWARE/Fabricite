#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer<TI;>;Lorg/spongepowered/configurate/util/CheckedFunction<TV;Ljava/lang/Object;Ljava/lang/Exception;>;)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<I:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
