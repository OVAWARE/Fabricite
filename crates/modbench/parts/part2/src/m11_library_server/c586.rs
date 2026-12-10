#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/TimeSource$NanoTimeSource",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/LongSupplier", "net/minecraft/util/TimeSource"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "get", descriptor: "(Ljava/util/concurrent/TimeUnit;)J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
