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
s1a = l1a.clone();
rt.put_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1871::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/concurrent/Callable")?;
rt.put_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "callable", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "this$0", "Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TrustedListenableFutureTask", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "callable", "Ljava/util/concurrent/Callable;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/concurrent/Callable", "call", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "this$0", "Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TrustedListenableFutureTask", "set", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "this$0", "Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TrustedListenableFutureTask", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask", "callable", "Ljava/util/concurrent/Callable;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/concurrent/Callable", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/TrustedListenableFutureTask$TrustedFutureInterruptibleTask",
    super_name: "com/google/common/util/concurrent/InterruptibleTask",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/TrustedListenableFutureTask;Ljava/util/concurrent/Callable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/concurrent/Callable<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isDone", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "runInterruptibly", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "afterRanInterruptiblySuccess", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "afterRanInterruptiblyFailure", descriptor: "(Ljava/lang/Throwable;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPendingString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "callable", descriptor: "Ljava/util/concurrent/Callable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/concurrent/Callable<TV;>;"), annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/util/concurrent/TrustedListenableFutureTask;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lcom/google/common/util/concurrent/InterruptibleTask<TV;>;"), annotations: &[] },
    record: &[],
};
