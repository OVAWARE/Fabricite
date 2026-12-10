#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
    l4a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/TimeoutFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1949::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = rt.new_object("com/google/common/util/concurrent/TimeoutFuture$Fire")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1947::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l6a = s0a.take();
s0a = l5a.clone();
s1a = l4a.clone();
s2a = l6a.clone();
s3j = l1j;
s4a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/concurrent/ScheduledExecutorService", "schedule", "(Ljava/lang/Runnable;JLjava/util/concurrent/TimeUnit;)Ljava/util/concurrent/ScheduledFuture;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?.r();
rt.put_field("com/google/common/util/concurrent/TimeoutFuture", "timer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l6a.clone();
s2a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1893::m11, &[]))?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1834::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/util/concurrent/ListenableFuture")?;
rt.put_field("com/google/common/util/concurrent/TimeoutFuture", "delegateRef", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "delegateRef", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "timer", "Ljava/util/concurrent/ScheduledFuture;", &s0a)?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 93; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("inputFuture=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 91; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l2a.clone();
s1a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Interface, "java/util/concurrent/ScheduledFuture", "getDelay", "(Ljava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l4j = s0j;
s0j = l4j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 91; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", remaining delay=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1j = l4j;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = Some(rt.intern(" ms]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 91; continue 'run;
}
91 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
93 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "delegateRef", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TimeoutFuture", "maybePropagateCancellationTo", "(Ljava/util/concurrent/Future;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "timer", "Ljava/util/concurrent/ScheduledFuture;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Interface, "java/util/concurrent/Future", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/TimeoutFuture", "delegateRef", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/TimeoutFuture", "timer", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "delegateRef", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture", "timer", "Ljava/util/concurrent/ScheduledFuture;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/util/concurrent/TimeoutFuture", "timer", &s1a, Value::R(s2a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/TimeoutFuture",
    super_name: "com/google/common/util/concurrent/FluentFuture$TrustedFuture",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;JLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/ScheduledExecutorService;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "pendingToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "afterDone", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/common/util/concurrent/TimeoutFuture;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/util/concurrent/TimeoutFuture;)Ljava/util/concurrent/ScheduledFuture;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$102", descriptor: "(Lcom/google/common/util/concurrent/TimeoutFuture;Ljava/util/concurrent/ScheduledFuture;)Ljava/util/concurrent/ScheduledFuture;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "delegateRef", descriptor: "Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "timer", descriptor: "Ljava/util/concurrent/ScheduledFuture;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/concurrent/ScheduledFuture<*>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/J2ktIncompatible;", "Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x30, signature: Some("<V:Ljava/lang/Object;>Lcom/google/common/util/concurrent/FluentFuture$TrustedFuture<TV;>;"), annotations: &[] },
    record: &[],
};
