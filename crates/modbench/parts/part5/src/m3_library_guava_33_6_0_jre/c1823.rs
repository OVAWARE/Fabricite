#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1707::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/lang/Object")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "lock", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", &s0a, Value::I(s1i))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1823::m7, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
match rt.invoke(Call::Interface, "java/lang/Runnable", "run", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1823::m8, &[Value::R(s0a.clone())])?;
pc = 24; continue 'run;
}
17 => {
l2a = s0a.take();
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1823::m8, &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
24 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 17; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", "Z", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l1a.clone();
return Ok(Value::I(s0i));
}
14 => {
l2a = s0a.take();
s0a = l1a.clone();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 14; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s1i = 1i32;
match rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", "I", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/lang/Object", "notifyAll", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
pc = 36; continue 'run;
}
31 => {
l2a = s0a.take();
s0a = l1a.clone();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 31; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/DirectExecutorService", "shutdown", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c559::m1"), &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", "Z", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", "I", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = 1i32;
pc = 26; continue 'run;
}
25 => {
s0i = 0i32;
pc = 26; continue 'run;
}
26 => {
s1a = l1a.clone();
return Ok(Value::I(s0i));
}
29 => {
l2a = s0a.take();
s0a = l1a.clone();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 29; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4j: i64 = 0i64;
let mut l6a: Ref = None;
let mut l7j: i64 = 0i64;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s1j = l1j;
s0j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toNanos", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)])?.j();
l4j = s0j;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l6a = s1a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", "Z", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", "I", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 34; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = 1i32;
s1a = l6a.clone();
return Ok(Value::I(s0i));
}
34 => {
s0j = l4j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 46; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = 0i32;
s1a = l6a.clone();
return Ok(Value::I(s0i));
}
46 => {
s0j = match rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
l7j = s0j;
s0a = match rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l0a.clone();
s1a = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2j = l4j;
match rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "timedWait", "(Ljava/lang/Object;J)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0j = l4j;
s1j = match rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
s2j = l7j;
s1j = s1j.wrapping_sub(s2j);
s0j = s0j.wrapping_sub(s1j);
l4j = s0j;
pc = 15; continue 'run;
}
77 => {
l9a = s0a.take();
s0a = l6a.clone();
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 77; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 77; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s0i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "shutdown", "Z", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = match rt.new_object("java/util/concurrent/RejectedExecutionException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("Executor already shutdown"));
match rt.invoke(Call::Special, "java/util/concurrent/RejectedExecutionException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
24 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
match rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l1a.clone();
pc = 44; continue 'run;
}
39 => {
l2a = s0a.take();
s0a = l1a.clone();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
44 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 39; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
match rt.put_field("com/google/common/util/concurrent/DirectExecutorService", "runningTasks", &s1a, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 30; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/util/concurrent/DirectExecutorService", "lock", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/lang/Object", "notifyAll", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
pc = 40; continue 'run;
}
35 => {
l3a = s0a.take();
s0a = l1a.clone();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 35; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/DirectExecutorService",
    super_name: "com/google/common/util/concurrent/AbstractListeningExecutorService",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "execute", descriptor: "(Ljava/lang/Runnable;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isShutdown", descriptor: "()Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shutdown", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shutdownNow", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<Ljava/lang/Runnable;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isTerminated", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "awaitTermination", descriptor: "(JLjava/util/concurrent/TimeUnit;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startTask", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endTask", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "lock", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "runningTasks", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "shutdown", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
