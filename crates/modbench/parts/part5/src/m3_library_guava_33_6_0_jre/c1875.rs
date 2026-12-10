#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/ListenableFuture",
    super_name: "java/lang/Object",
    interfaces: &["java/util/concurrent/Future"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "addListener", descriptor: "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;", "Lorg/jspecify/annotations/NullMarked;"],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/concurrent/Future<TV;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[("value", AnnotationValue::Str("Use the methods in Futures (like immediateFuture) or SettableFuture"))] }, Annotation { descriptor: "Lorg/jspecify/annotations/NullMarked;", values: &[] }] },
    record: &[],
};
