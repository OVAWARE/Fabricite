#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/meta/Constraint$Factory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "make", descriptor: "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TA;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint<TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<A::Ljava/lang/annotation/Annotation;V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
