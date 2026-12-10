#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "wasInterrupted", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "cause", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/concurrent/CancellationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Task was cancelled."));
rt.invoke(Call::Special, "java/util/concurrent/CancellationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "cause", "Ljava/lang/Throwable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/CancellationException", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "GENERATE_CANCELLATION_CAUSES", "Z")?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = None;
rt.put_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_CANCELLED", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_INTERRUPTED", Value::R(s0a.clone()))?;
pc = 41; continue 'run;
}
17 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1685::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
rt.put_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_CANCELLED", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1685::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
rt.put_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_INTERRUPTED", Value::R(s0a.clone()))?;
pc = 41; continue 'run;
}
41 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFuture$Cancellation",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(ZLjava/lang/Throwable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCancellationException", descriptor: "()Ljava/util/concurrent/CancellationException;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CAUSELESS_INTERRUPTED", descriptor: "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "CAUSELESS_CANCELLED", descriptor: "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "wasInterrupted", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "cause", descriptor: "Ljava/lang/Throwable;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
