#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2j = rt.init("com/google/common/util/concurrent/Internal").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1867::m0, &[Value::R(s2a.clone())]))?.j();
s3a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0a = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListeningExecutorService", "invokeAll", "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2j = rt.init("com/google/common/util/concurrent/Internal").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1867::m0, &[Value::R(s2a.clone())]))?.j();
s3a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0a = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListeningExecutorService", "invokeAny", "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1j = rt.init("com/google/common/util/concurrent/Internal").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1867::m0, &[Value::R(s1a.clone())]))?.j();
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListeningExecutorService", "awaitTermination", "(JLjava/util/concurrent/TimeUnit;)Z", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/ListeningExecutorService",
    super_name: "java/lang/Object",
    interfaces: &["java/util/concurrent/ExecutorService"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "submit", descriptor: "(Ljava/util/concurrent/Callable;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TT;>;)Lcom/google/common/util/concurrent/ListenableFuture<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Runnable;)Lcom/google/common/util/concurrent/ListenableFuture<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;Ljava/lang/Object;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Runnable;TT;)Lcom/google/common/util/concurrent/ListenableFuture<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "invokeAll", descriptor: "(Ljava/util/Collection;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;)Ljava/util/List<Ljava/util/concurrent/Future<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "invokeAll", descriptor: "(Ljava/util/Collection;JLjava/util/concurrent/TimeUnit;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;JLjava/util/concurrent/TimeUnit;)Ljava/util/List<Ljava/util/concurrent/Future<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "invokeAll", descriptor: "(Ljava/util/Collection;Ljava/time/Duration;)Ljava/util/List;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;Ljava/time/Duration;)Ljava/util/List<Ljava/util/concurrent/Future<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "invokeAny", descriptor: "(Ljava/util/Collection;Ljava/time/Duration;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/concurrent/Callable<TT;>;>;Ljava/time/Duration;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "awaitTermination", descriptor: "(Ljava/time/Duration;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Future;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;", "Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x601, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[("value", AnnotationValue::Str("Use TestingExecutors.sameThreadScheduledExecutor, or wrap a real Executor from java.util.concurrent.Executors with MoreExecutors.listeningDecorator"))] }] },
    record: &[],
};
