#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/FullIncluder",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigIncluder", "com/typesafe/config/ConfigIncluderFile", "com/typesafe/config/ConfigIncluderURL", "com/typesafe/config/ConfigIncluderClasspath"],
    is_interface: true,
    methods: &[

    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x600, signature: None, annotations: &[] },
    record: &[],
};
