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
rt.put_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "owner", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "future", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "owner", "Lcom/google/common/util/concurrent/AbstractFuture;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 12; continue 'run; }
pc = 11; continue 'run;
}
11 => {
return Ok(Value::Void);
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1692::m31"), &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "owner", "Lcom/google/common/util/concurrent/AbstractFuture;", &s0a)?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1702::m2"), &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "owner", "Lcom/google/common/util/concurrent/AbstractFuture;", &s0a)?.r();
s1i = 0i32;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1692::m32"), &[Value::R(s0a.clone()), Value::I(s1i)]))?;
pc = 40; continue 'run;
}
40 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture;Lcom/google/common/util/concurrent/ListenableFuture;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFuture<TV;>;Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "owner", descriptor: "Lcom/google/common/util/concurrent/AbstractFuture;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/util/concurrent/AbstractFuture<TV;>;"), annotations: &[] } }, FieldInfo { name: "future", descriptor: "Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
