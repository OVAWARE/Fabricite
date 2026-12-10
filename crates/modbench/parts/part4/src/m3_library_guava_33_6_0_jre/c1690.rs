#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFuture$Trusted",
    super_name: "java/lang/Object",
    interfaces: &["com/google/common/util/concurrent/ListenableFuture"],
    is_interface: true,
    methods: &[

    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x600, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] },
    record: &[],
};
