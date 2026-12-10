#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/util/concurrent/atomic/AtomicReference", "<init>", "()V", &[Value::R(s0a.clone())])?;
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
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = None;
s2a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 14; continue 'run; }
pc = 13; continue 'run;
}
13 => {
return Ok(Value::Void);
}
14 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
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
l2i = s0i;
s0a = None;
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0i = l2i;
if s0i == 0 { pc = 41; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "runInterruptibly", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 57; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1871::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 57; continue 'run;
}
57 => {
s0i = l2i;
if s0i == 0 { pc = 189; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 77; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/google/common/util/concurrent/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1894::m0, &[Value::R(s1a.clone())]))?.r();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblySuccess", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 189; continue 'run;
}
77 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblyFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 189; continue 'run;
}
86 => {
l5a = s0a.take();
s0a = l5a.clone();
match rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l5a.clone();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 113; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1871::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 113; continue 'run;
}
113 => {
s0i = l2i;
if s0i == 0 { pc = 189; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 133; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/google/common/util/concurrent/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1894::m0, &[Value::R(s1a.clone())]))?.r();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblySuccess", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 189; continue 'run;
}
133 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblyFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 189; continue 'run;
}
142 => {
l6a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 160; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1871::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 160; continue 'run;
}
160 => {
s0i = l2i;
if s0i == 0 { pc = 186; continue 'run; }
pc = 164; continue 'run;
}
164 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 180; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/google/common/util/concurrent/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1894::m0, &[Value::R(s1a.clone())]))?.r();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblySuccess", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 186; continue 'run;
}
180 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "afterRanInterruptiblyFailure", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 186; continue 'run;
}
186 => {
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
189 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 86; continue 'run; } s0a = Some(thrown.0); pc = 142; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 142; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/InterruptibleTask$Blocker"));
if s0i != 0 { pc = 32; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l4a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", "Ljava/lang/Runnable;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 110; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/InterruptibleTask$Blocker"));
if s0i == 0 { pc = 47; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/InterruptibleTask$Blocker")?;
l5a = s0a.take();
pc = 47; continue 'run;
}
47 => {
l3i = l3i.wrapping_add(1i32);
s0i = l3i;
s1i = 1000i32;
if s0i <= s1i { pc = 98; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l4a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", "Ljava/lang/Runnable;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 77; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", "Ljava/lang/Runnable;")?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 98; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i != 0 { pc = 87; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0i = l2i;
if s0i == 0 { pc = 91; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0i = 1i32;
pc = 92; continue 'run;
}
91 => {
s0i = 0i32;
pc = 92; continue 'run;
}
92 => {
l2i = s0i;
s0a = l5a.clone();
rt.invoke(Call::Static, "java/util/concurrent/locks/LockSupport", "park", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone())])?;
pc = 98; continue 'run;
}
98 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l4a = s0a.take();
pc = 16; continue 'run;
}
110 => {
s0i = l2i;
if s0i == 0 { pc = 118; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())])?;
pc = 118; continue 'run;
}
118 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Thread"));
if s0i == 0 { pc = 108; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.new_object("com/google/common/util/concurrent/InterruptibleTask$Blocker")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1869::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
rt.init("com/google/common/util/concurrent/InterruptibleTask$Blocker").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1869::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 108; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s0a = match rt.check_cast(s0a.take(), "java/lang/Thread") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.invoke(Call::Virtual, "java/lang/Thread", "interrupt", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "getAndSet", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", "Ljava/lang/Runnable;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 73; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Thread")?;
rt.invoke(Call::Static, "java/util/concurrent/locks/LockSupport", "unpark", "(Ljava/lang/Thread;)V", &[Value::R(s0a.clone())])?;
pc = 73; continue 'run;
}
73 => {
pc = 108; continue 'run;
}
76 => {
l4a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "getAndSet", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", "Ljava/lang/Runnable;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 105; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Thread")?;
rt.invoke(Call::Static, "java/util/concurrent/locks/LockSupport", "unpark", "(Ljava/lang/Thread;)V", &[Value::R(s0a.clone())])?;
pc = 105; continue 'run;
}
105 => {
s0a = l4a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
108 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 76; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", "Ljava/lang/Runnable;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 21; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = Some(rt.intern("running=[DONE]"));
l2a = s0a.take();
pc = 78; continue 'run;
}
21 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/InterruptibleTask$Blocker"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = Some(rt.intern("running=[INTERRUPTED]"));
l2a = s0a.take();
pc = 78; continue 'run;
}
34 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Thread"));
if s0i == 0 { pc = 75; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("running=[RUNNING ON "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Thread")?;
s1a = rt.invoke(Call::Virtual, "java/lang/Thread", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 78; continue 'run;
}
75 => {
s0a = Some(rt.intern("running=[NOT STARTED YET]"));
l2a = s0a.take();
pc = 78; continue 'run;
}
78 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/InterruptibleTask", "toPendingString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("java/util/concurrent/locks/LockSupport"));
l0a = s0a.take();
s0a = rt.new_object("com/google/common/util/concurrent/InterruptibleTask$DoNothingRunnable")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1870::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/common/util/concurrent/InterruptibleTask", "DONE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/util/concurrent/InterruptibleTask$DoNothingRunnable")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1870::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/common/util/concurrent/InterruptibleTask", "PARKED", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/InterruptibleTask",
    super_name: "java/util/concurrent/atomic/AtomicReference",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "waitForInterrupt", descriptor: "(Ljava/lang/Thread;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isDone", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "runInterruptibly", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "afterRanInterruptiblySuccess", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "afterRanInterruptiblyFailure", descriptor: "(Ljava/lang/Throwable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "interruptTask", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toPendingString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DONE", descriptor: "Ljava/lang/Runnable;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARKED", descriptor: "Ljava/lang/Runnable;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_BUSY_WAIT_SPINS", descriptor: "I", is_static: true, constant: Some(Constant::Int(1000)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;", "Lcom/google/j2objc/annotations/ReflectionSupport;"],
    meta: Meta { access: 0x420, signature: Some("<T:Ljava/lang/Object;>Ljava/util/concurrent/atomic/AtomicReference<Ljava/lang/Runnable;>;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
