#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/Conformance$Note",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/annotation/Annotation"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "value", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "weight", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: Some(AnnotationValue::Int(3)) },
    ],
    fields: &[],
    annotations: &["Ljava/lang/annotation/Retention;"],
    meta: Meta { access: 0x2600, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/annotation/Retention;", values: &[("value", AnnotationValue::Enum("Ljava/lang/annotation/RetentionPolicy;", "RUNTIME"))] }] },
    record: &[],
};
