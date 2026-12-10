#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractCatchingFuture").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1682::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractCatchingFuture").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1682::m1"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
    l4a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s1j = l1j;
s2a = l3a.clone();
s3a = l4a.clone();
s0a = rt.init("com/google/common/util/concurrent/TimeoutFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1949::m0, &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractTransformFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1736::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractTransformFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1736::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/util/concurrent/Futures$CallbackListener")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1849::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = l2a.clone();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/concurrent/Future", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = Some(rt.intern("Future was expected to be done: %s"));
s2a = l0a.clone();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m32"), &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l0a.clone();
s0a = rt.init("com/google/common/util/concurrent/Uninterruptibles").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1958::m8, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/Futures",
    super_name: "com/google/common/util/concurrent/GwtFuturesCatchingSpecialization",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "immediateFuture", descriptor: "(Ljava/lang/Object;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(TV;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immediateVoidFuture", descriptor: "()Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/util/concurrent/ListenableFuture<Ljava/lang/Void;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immediateFailedFuture", descriptor: "(Ljava/lang/Throwable;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Throwable;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immediateCancelledFuture", descriptor: "()Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>()Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/util/concurrent/Callable;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submit", descriptor: "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<Ljava/lang/Void;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "submitAsync", descriptor: "(Lcom/google/common/util/concurrent/AsyncCallable;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AsyncCallable<TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "scheduleAsync", descriptor: "(Lcom/google/common/util/concurrent/AsyncCallable;Ljava/time/Duration;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AsyncCallable<TO;>;Ljava/time/Duration;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "scheduleAsync", descriptor: "(Lcom/google/common/util/concurrent/AsyncCallable;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AsyncCallable<TO;>;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "catching", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Class;Lcom/google/common/base/Function;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Throwable;>(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;Ljava/lang/Class<TX;>;Lcom/google/common/base/Function<-TX;+TV;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "catchingAsync", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Class;Lcom/google/common/util/concurrent/AsyncFunction;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Throwable;>(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;Ljava/lang/Class<TX;>;Lcom/google/common/util/concurrent/AsyncFunction<-TX;+TV;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withTimeout", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/time/Duration;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;Ljava/time/Duration;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withTimeout", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "transformAsync", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/util/concurrent/AsyncFunction;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TI;>;Lcom/google/common/util/concurrent/AsyncFunction<-TI;+TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/base/Function;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TI;>;Lcom/google/common/base/Function<-TI;+TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lazyTransform", descriptor: "(Ljava/util/concurrent/Future;Lcom/google/common/base/Function;)Ljava/util/concurrent/Future;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TI;>;Lcom/google/common/base/Function<-TI;+TO;>;)Ljava/util/concurrent/Future<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allAsList", descriptor: "([Lcom/google/common/util/concurrent/ListenableFuture;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<V:Ljava/lang/Object;>([Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)Lcom/google/common/util/concurrent/ListenableFuture<Ljava/util/List<TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "allAsList", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;>;)Lcom/google/common/util/concurrent/ListenableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "whenAllComplete", descriptor: "([Lcom/google/common/util/concurrent/ListenableFuture;)Lcom/google/common/util/concurrent/Futures$FutureCombiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<V:Ljava/lang/Object;>([Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)Lcom/google/common/util/concurrent/Futures$FutureCombiner<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "whenAllComplete", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/util/concurrent/Futures$FutureCombiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;>;)Lcom/google/common/util/concurrent/Futures$FutureCombiner<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "whenAllSucceed", descriptor: "([Lcom/google/common/util/concurrent/ListenableFuture;)Lcom/google/common/util/concurrent/Futures$FutureCombiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<V:Ljava/lang/Object;>([Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)Lcom/google/common/util/concurrent/Futures$FutureCombiner<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "whenAllSucceed", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/util/concurrent/Futures$FutureCombiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;>;)Lcom/google/common/util/concurrent/Futures$FutureCombiner<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nonCancellationPropagating", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "successfulAsList", descriptor: "([Lcom/google/common/util/concurrent/ListenableFuture;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<V:Ljava/lang/Object;>([Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)Lcom/google/common/util/concurrent/ListenableFuture<Ljava/util/List<TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "successfulAsList", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;>;)Lcom/google/common/util/concurrent/ListenableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "inCompletionOrder", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TT;>;>;)Lcom/google/common/collect/ImmutableList<Lcom/google/common/util/concurrent/ListenableFuture<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "gwtCompatibleToArray", descriptor: "(Ljava/lang/Iterable;)[Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/util/concurrent/ListenableFuture<+TT;>;>;)[Lcom/google/common/util/concurrent/ListenableFuture<+TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addCallback", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/util/concurrent/FutureCallback;Ljava/util/concurrent/Executor;)V", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;Lcom/google/common/util/concurrent/FutureCallback<-TV;>;Ljava/util/concurrent/Executor;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getDone", descriptor: "(Ljava/util/concurrent/Future;)Ljava/lang/Object;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getChecked", descriptor: "(Ljava/util/concurrent/Future;Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Exception;>(Ljava/util/concurrent/Future<TV;>;Ljava/lang/Class<TX;>;)TV;^TX;"), annotations: &[] }, default: None },
        MethodInfo { name: "getChecked", descriptor: "(Ljava/util/concurrent/Future;Ljava/lang/Class;Ljava/time/Duration;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Exception;>(Ljava/util/concurrent/Future<TV;>;Ljava/lang/Class<TX;>;Ljava/time/Duration;)TV;^TX;"), annotations: &[] }, default: None },
        MethodInfo { name: "getChecked", descriptor: "(Ljava/util/concurrent/Future;Ljava/lang/Class;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Exception;>(Ljava/util/concurrent/Future<TV;>;Ljava/lang/Class<TX;>;JLjava/util/concurrent/TimeUnit;)TV;^TX;"), annotations: &[] }, default: None },
        MethodInfo { name: "getUnchecked", descriptor: "(Ljava/util/concurrent/Future;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$inCompletionOrder$0", descriptor: "(Lcom/google/common/util/concurrent/Futures$InCompletionOrderState;Lcom/google/common/collect/ImmutableList;I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$scheduleAsync$0", descriptor: "(Ljava/util/concurrent/Future;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
