#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/meta/Required",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/annotation/Annotation"],
    is_interface: true,
    methods: &[

    ],
    fields: &[],
    annotations: &["Ljava/lang/annotation/Documented;", "Ljava/lang/annotation/Retention;", "Ljava/lang/annotation/Target;", "Lorg/checkerframework/framework/qual/SubtypeOf;"],
    meta: Meta { access: 0x2601, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/annotation/Documented;", values: &[] }, Annotation { descriptor: "Ljava/lang/annotation/Retention;", values: &[("value", AnnotationValue::Enum("Ljava/lang/annotation/RetentionPolicy;", "RUNTIME"))] }, Annotation { descriptor: "Ljava/lang/annotation/Target;", values: &[("value", AnnotationValue::Array(&[AnnotationValue::Enum("Ljava/lang/annotation/ElementType;", "FIELD")]))] }, Annotation { descriptor: "Lorg/checkerframework/framework/qual/SubtypeOf;", values: &[("value", AnnotationValue::Array(&[AnnotationValue::Class("Lorg/checkerframework/checker/nullness/qual/NonNull;")]))] }] },
    record: &[],
};
