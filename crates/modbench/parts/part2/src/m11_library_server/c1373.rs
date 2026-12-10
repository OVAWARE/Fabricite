#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/thread/TaskScheduler",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/AutoCloseable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "name", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "schedule", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TR;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "close", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapRunnable", descriptor: "(Ljava/lang/Runnable;)Ljava/lang/Runnable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Runnable;)TR;"), annotations: &[] }, default: None },
        MethodInfo { name: "scheduleWithResult", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<Source:Ljava/lang/Object;>(Ljava/util/function/Consumer<Ljava/util/concurrent/CompletableFuture<TSource;>;>;)Ljava/util/concurrent/CompletableFuture<TSource;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrapExecutor", descriptor: "(Ljava/lang/String;Ljava/util/concurrent/Executor;)Lnet/minecraft/util/thread/TaskScheduler;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;Ljava/util/concurrent/Executor;)Lnet/minecraft/util/thread/TaskScheduler<Ljava/lang/Runnable;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$scheduleWithResult$0", descriptor: "(Ljava/util/function/Consumer;Ljava/util/concurrent/CompletableFuture;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<R::Ljava/lang/Runnable;>Ljava/lang/Object;Ljava/lang/AutoCloseable;"), annotations: &[] },
    record: &[],
};
