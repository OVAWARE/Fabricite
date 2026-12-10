#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AsyncFunction",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "apply", descriptor: "(Ljava/lang/Object;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TI;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;", "Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x601, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
