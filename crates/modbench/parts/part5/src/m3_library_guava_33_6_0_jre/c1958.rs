#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/concurrent/Future", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())])?;
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
21 => {
l2a = s0a.take();
s0i = 1i32;
l1i = s0i;
pc = 2; continue 'run;
}
27 => {
l3a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 38; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())])?;
pc = 38; continue 'run;
}
38 => {
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InterruptedException") { s0a = Some(thrown.0); pc = 21; continue 'run; } s0a = Some(thrown.0); pc = 27; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/Uninterruptibles",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "awaitUninterruptibly", descriptor: "(Ljava/util/concurrent/CountDownLatch;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitUninterruptibly", descriptor: "(Ljava/util/concurrent/CountDownLatch;Ljava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitUninterruptibly", descriptor: "(Ljava/util/concurrent/CountDownLatch;JLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitUninterruptibly", descriptor: "(Ljava/util/concurrent/locks/Condition;Ljava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitUninterruptibly", descriptor: "(Ljava/util/concurrent/locks/Condition;JLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "joinUninterruptibly", descriptor: "(Ljava/lang/Thread;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "joinUninterruptibly", descriptor: "(Ljava/lang/Thread;Ljava/time/Duration;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "joinUninterruptibly", descriptor: "(Ljava/lang/Thread;JLjava/util/concurrent/TimeUnit;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUninterruptibly", descriptor: "(Ljava/util/concurrent/Future;)Ljava/lang/Object;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getUninterruptibly", descriptor: "(Ljava/util/concurrent/Future;Ljava/time/Duration;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;Ljava/time/Duration;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getUninterruptibly", descriptor: "(Ljava/util/concurrent/Future;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;JLjava/util/concurrent/TimeUnit;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "takeUninterruptibly", descriptor: "(Ljava/util/concurrent/BlockingQueue;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/concurrent/BlockingQueue<TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "putUninterruptibly", descriptor: "(Ljava/util/concurrent/BlockingQueue;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/concurrent/BlockingQueue<TE;>;TE;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "sleepUninterruptibly", descriptor: "(Ljava/time/Duration;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sleepUninterruptibly", descriptor: "(JLjava/util/concurrent/TimeUnit;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAcquireUninterruptibly", descriptor: "(Ljava/util/concurrent/Semaphore;Ljava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAcquireUninterruptibly", descriptor: "(Ljava/util/concurrent/Semaphore;JLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAcquireUninterruptibly", descriptor: "(Ljava/util/concurrent/Semaphore;ILjava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAcquireUninterruptibly", descriptor: "(Ljava/util/concurrent/Semaphore;IJLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryLockUninterruptibly", descriptor: "(Ljava/util/concurrent/locks/Lock;Ljava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryLockUninterruptibly", descriptor: "(Ljava/util/concurrent/locks/Lock;JLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitTerminationUninterruptibly", descriptor: "(Ljava/util/concurrent/ExecutorService;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitTerminationUninterruptibly", descriptor: "(Ljava/util/concurrent/ExecutorService;Ljava/time/Duration;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitTerminationUninterruptibly", descriptor: "(Ljava/util/concurrent/ExecutorService;JLjava/util/concurrent/TimeUnit;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
