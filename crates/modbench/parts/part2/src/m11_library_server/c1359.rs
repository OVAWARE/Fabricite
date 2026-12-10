#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/util/thread/BlockableEventLoop", "delayedCrash", "Ljava/util/function/Supplier;")?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c1359::m26, descriptor: "(Lnet/minecraft/CrashReport;)Lnet/minecraft/CrashReport;", is_static: true }, vec![Value::R(s0a.clone())]);
rt.put_static("net/minecraft/util/thread/BlockableEventLoop", "delayedCrash", Value::R(s0a.clone()))?;
pc = 39; continue 'run;
}
20 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/CrashReport")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/CrashReport", "getException", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/CrashReport", "getException", "()Ljava/lang/Throwable;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 39; continue 'run;
}
39 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "com/mojang/logging/LogUtils", "getLogger", "()Lorg/slf4j/Logger;", &[])?.r();
rt.put_static("net/minecraft/util/thread/BlockableEventLoop", "LOGGER", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/thread/BlockableEventLoop",
    super_name: "java/lang/Object",
    interfaces: &["java/util/concurrent/Executor", "net/minecraft/util/thread/TaskScheduler", "net/minecraft/util/profiling/metrics/ProfilerMeasured"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Z)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shouldRun", descriptor: "(Ljava/lang/Runnable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(TR;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isSameThread", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRunningThread", descriptor: "()Ljava/lang/Thread;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "scheduleExecutables", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPendingTasksCount", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/util/function/Supplier;)Ljava/util/concurrent/CompletableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/function/Supplier<TV;>;)Ljava/util/concurrent/CompletableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submitAsync", descriptor: "(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture<Ljava/lang/Void;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Runnable;)Ljava/util/concurrent/CompletableFuture<Ljava/lang/Void;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "executeBlocking", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "schedule", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TR;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "execute", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "executeIfPossible", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dropAllTasks", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "runAllTasks", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shouldRunAllTasks", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pollTask", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "managedBlock", descriptor: "(Ljava/util/function/BooleanSupplier;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "waitForTasks", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doRunTask", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: Some("(TR;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "profiledMetrics", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<Lnet/minecraft/util/profiling/metrics/MetricSampler;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isNonRecoverable", descriptor: "(Ljava/lang/Throwable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "throwDelayedException", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "delayCrash", descriptor: "(Lnet/minecraft/CrashReport;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relayDelayCrash", descriptor: "(Lnet/minecraft/CrashReport;)V", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x29, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$relayDelayCrash$0", descriptor: "(Lnet/minecraft/CrashReport;)Lnet/minecraft/CrashReport;", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$delayCrash$0", descriptor: "(Lnet/minecraft/CrashReport;)Lnet/minecraft/CrashReport;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$submitAsync$0", descriptor: "(Ljava/lang/Runnable;)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BLOCK_TIME_NANOS", descriptor: "J", is_static: true, constant: Some(Constant::Long(100000)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "delayedCrash", descriptor: "Ljava/util/function/Supplier;", is_static: true, constant: None, meta: Meta { access: 0x4a, signature: Some("Ljava/util/function/Supplier<Lnet/minecraft/CrashReport;>;"), annotations: &[] } }, FieldInfo { name: "propagatesCrashes", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "LOGGER", descriptor: "Lorg/slf4j/Logger;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "pendingRunnables", descriptor: "Ljava/util/Queue;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Queue<TR;>;"), annotations: &[] } }, FieldInfo { name: "blockingCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<R::Ljava/lang/Runnable;>Ljava/lang/Object;Ljava/util/concurrent/Executor;Lnet/minecraft/util/thread/TaskScheduler<TR;>;Lnet/minecraft/util/profiling/metrics/ProfilerMeasured;"), annotations: &[] },
    record: &[],
};
