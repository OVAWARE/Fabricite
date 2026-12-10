#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/util/concurrent/Futures$CallbackListener", "future", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/internal/InternalFutureFailureAccess"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/internal/InternalFutureFailureAccess")?;
s0a = rt.init("com/google/common/util/concurrent/internal/InternalFutures").and_then(|()| rt.enter(calcite_modkit::linked!("m2_library_failureaccess::c1::m0"), &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 36; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", "Lcom/google/common/util/concurrent/FutureCallback;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/FutureCallback", "onFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
36 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/google/common/util/concurrent/Futures").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1854::m29, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
pc = 74; continue 'run;
}
47 => {
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", "Lcom/google/common/util/concurrent/FutureCallback;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/ExecutionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/FutureCallback", "onFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
62 => {
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", "Lcom/google/common/util/concurrent/FutureCallback;", &s0a)?.r();
s1a = l2a.clone();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/FutureCallback", "onFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
74 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", "Lcom/google/common/util/concurrent/FutureCallback;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/FutureCallback", "onSuccess", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 47; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 62; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/MoreObjects").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c104::m1"), &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/util/concurrent/Futures$CallbackListener", "callback", "Lcom/google/common/util/concurrent/FutureCallback;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "addValue", "(Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/MoreObjects$ToStringHelper", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/Futures$CallbackListener",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/util/concurrent/FutureCallback;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<TV;>;Lcom/google/common/util/concurrent/FutureCallback<-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "future", descriptor: "Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] } }, FieldInfo { name: "callback", descriptor: "Lcom/google/common/util/concurrent/FutureCallback;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/util/concurrent/FutureCallback<-TV;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
