#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("net/minecraft/util/Util$2", "val$threadName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("net/minecraft/util/Util$2", "val$name", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Special, "java/util/concurrent/ForkJoinWorkerThread", "<init>", "(Ljava/util/concurrent/ForkJoinPool;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/util/Util$2", "val$threadName", "Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/util/Util$2", "val$name", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Static, "com/mojang/jtracy/TracyClient", "setThreadName", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/util/concurrent/ForkJoinWorkerThread", "onStart", "()V", &[Value::R(s0a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("{} died"));
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/util/Util$2", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.invoke(Call::Interface, "org/slf4j/Logger", "warn", "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 36; continue 'run;
}
22 => {
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("{} shutdown"));
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/util/Util$2", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Interface, "org/slf4j/Logger", "debug", "(Ljava/lang/String;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Special, "java/util/concurrent/ForkJoinWorkerThread", "onTermination", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/Util$2",
    super_name: "java/util/concurrent/ForkJoinWorkerThread",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/concurrent/ForkJoinPool;Ljava/lang/String;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onStart", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onTermination", descriptor: "(Ljava/lang/Throwable;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$threadName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
