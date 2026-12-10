#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "thread", "Ljava/lang/Thread;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 18; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "thread", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
rt.invoke(Call::Static, "java/util/concurrent/locks/LockSupport", "unpark", "(Ljava/lang/Thread;)V", &[Value::R(s0a.clone())])?;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFutureState$Waiter")?;
s1a = s0a.clone(); 
s2i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1701::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
rt.put_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFutureState$Waiter",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setNext", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unpark", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TOMBSTONE", descriptor: "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "thread", descriptor: "Ljava/lang/Thread;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "next", descriptor: "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
