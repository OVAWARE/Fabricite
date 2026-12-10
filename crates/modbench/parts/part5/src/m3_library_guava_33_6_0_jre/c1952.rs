#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/TrustedListenableFutureTask")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1952::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/TrustedListenableFutureTask")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.invoke(Call::Static, "java/util/concurrent/Executors", "callable", "(Ljava/lang/Runnable;Ljava/lang/Object;)Ljava/util/concurrent/Callable;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1952::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1834::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1951::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.put_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", "Lcom/google/common/util/concurrent/InterruptibleTask;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "run", "()V", &[Value::R(s0a.clone())])?;
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m19, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TrustedListenableFutureTask", "wasInterrupted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", "Lcom/google/common/util/concurrent/InterruptibleTask;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "interruptTask", "()V", &[Value::R(s0a.clone())])?;
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask", "task", "Lcom/google/common/util/concurrent/InterruptibleTask;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("task=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m24, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/TrustedListenableFutureTask",
    super_name: "com/google/common/util/concurrent/FluentFuture$TrustedFuture",
    interfaces: &["java/util/concurrent/RunnableFuture"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Lcom/google/common/util/concurrent/AsyncCallable;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AsyncCallable<TV;>;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Ljava/util/concurrent/Callable;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Callable<TV;>;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Ljava/lang/Runnable;Ljava/lang/Object;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Runnable;TV;)Lcom/google/common/util/concurrent/TrustedListenableFutureTask<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/concurrent/Callable;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/concurrent/Callable<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/AsyncCallable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AsyncCallable<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "afterDone", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pendingToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "task", descriptor: "Lcom/google/common/util/concurrent/InterruptibleTask;", is_static: false, constant: None, meta: Meta { access: 0x42, signature: Some("Lcom/google/common/util/concurrent/InterruptibleTask<*>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x20, signature: Some("<V:Ljava/lang/Object;>Lcom/google/common/util/concurrent/FluentFuture$TrustedFuture<TV;>;Ljava/util/concurrent/RunnableFuture<TV;>;"), annotations: &[] },
    record: &[],
};
