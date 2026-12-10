#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/util/concurrent/TimeoutFuture$Fire", "timeoutFutureRef", &s0a, Value::R(s1a.clone()))?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5j: i64 = 0i64;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/TimeoutFuture$Fire", "timeoutFutureRef", "Lcom/google/common/util/concurrent/TimeoutFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 9; continue 'run;
}
9 => {
return Ok(Value::Void);
}
10 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/TimeoutFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1949::m4, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 19; continue 'run;
}
19 => {
return Ok(Value::Void);
}
20 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/TimeoutFuture$Fire", "timeoutFutureRef", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TimeoutFuture", "setFuture", "(Lcom/google/common/util/concurrent/ListenableFuture;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 205; continue 'run;
}
43 => {
s0a = l1a.clone();
s0a = match rt.init("com/google/common/util/concurrent/TimeoutFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1949::m5, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l1a.clone();
s1a = None;
s0a = match rt.init("com/google/common/util/concurrent/TimeoutFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1949::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = Some(rt.intern("Timed out"));
l4a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 117; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l3a.clone();
s1a = match rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0j = match rt.invoke(Call::Interface, "java/util/concurrent/ScheduledFuture", "getDelay", "(Ljava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
s0j = match rt.invoke(Call::Static, "java/lang/Math", "abs", "(J)J", &[Value::J(s0j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
l5j = s0j;
s0j = l5j;
s1j = 10i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 117; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l4a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern(" (timeout delayed by "));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1j = l5j;
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern(" ms after scheduled time)"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
pc = 117; continue 'run;
}
117 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l4a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern(": "));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
s0a = l1a.clone();
s1a = match rt.new_object("com/google/common/util/concurrent/TimeoutFuture$TimeoutFutureException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3a = l4a.clone();
s4a = None;
match rt.enter(crate::m3_library_guava_33_6_0_jre::c1948::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TimeoutFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 181; continue 'run;
}
161 => {
l7a = s0a.take();
s0a = l1a.clone();
s1a = match rt.new_object("com/google/common/util/concurrent/TimeoutFuture$TimeoutFutureException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3a = l4a.clone();
s4a = None;
match rt.enter(crate::m3_library_guava_33_6_0_jre::c1948::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/TimeoutFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = l7a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
181 => {
s0a = l2a.clone();
s1i = 1i32;
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 205; continue 'run;
}
192 => {
l8a = s0a.take();
s0a = l2a.clone();
s1i = 1i32;
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
205 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 192; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 161; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/TimeoutFuture$Fire",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/TimeoutFuture;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/TimeoutFuture<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "timeoutFutureRef", descriptor: "Lcom/google/common/util/concurrent/TimeoutFuture;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/common/util/concurrent/TimeoutFuture<TV;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
