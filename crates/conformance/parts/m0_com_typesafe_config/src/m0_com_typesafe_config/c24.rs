#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigList",
    super_name: "java/lang/Object",
    interfaces: &["java/util/List", "com/typesafe/config/ConfigValue"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/List<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigList;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/List<Lcom/typesafe/config/ConfigValue;>;Lcom/typesafe/config/ConfigValue;"), annotations: &[] },
    record: &[],
};
