#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/InterruptedException"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())])?;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Error"));
if s0i == 0 { pc = 24; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/StackOverflowError"));
if s0i != 0 { pc = 24; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Error")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
24 => {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "blockingGet", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "blockingGet", "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/Platform",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "isInstanceOfThrowableClass", descriptor: "(Ljava/lang/Throwable;Ljava/lang/Class;)Z", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/lang/Throwable;Ljava/lang/Class<+Ljava/lang/Throwable;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "restoreInterruptIfIsInterruptedException", descriptor: "(Ljava/lang/Throwable;)V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "interruptCurrentThread", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rethrowIfErrorOtherThanStackOverflow", descriptor: "(Ljava/lang/Throwable;)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture;)Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AbstractFuture<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture;JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/AbstractFuture<TV;>;JLjava/util/concurrent/TimeUnit;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
