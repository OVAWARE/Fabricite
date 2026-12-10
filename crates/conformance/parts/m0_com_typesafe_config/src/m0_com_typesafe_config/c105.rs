#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/MergeableValue",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigMergeable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "toFallbackValue", descriptor: "()Lcom/typesafe/config/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x600, signature: None, annotations: &[] },
    record: &[],
};
