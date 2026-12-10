#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/annotations/JsonAdapter",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/annotation/Annotation"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "value", descriptor: "()Ljava/lang/Class;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/lang/Class<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullSafe", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: Some(AnnotationValue::Bool(true)) },
    ],
    fields: &[],
    annotations: &["Ljava/lang/annotation/Retention;", "Ljava/lang/annotation/Target;"],
    meta: Meta { access: 0x2601, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/annotation/Retention;", values: &[("value", AnnotationValue::Enum("Ljava/lang/annotation/RetentionPolicy;", "RUNTIME"))] }, Annotation { descriptor: "Ljava/lang/annotation/Target;", values: &[("value", AnnotationValue::Array(&[AnnotationValue::Enum("Ljava/lang/annotation/ElementType;", "TYPE"), AnnotationValue::Enum("Ljava/lang/annotation/ElementType;", "FIELD")]))] }] },
    record: &[],
};
