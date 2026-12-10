#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "casListeners", "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFuture$Listener;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "gasListeners", "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "casValue", "(Lcom/google/common/util/concurrent/AbstractFutureState;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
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
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "listenersField", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
l2a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 26; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$Waiter", "unpark", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "next", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l2a = s0a.take();
pc = 10; continue 'run;
}
26 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14j: i64 = 0i64;
let mut l16j: i64 = 0i64;
let mut l18j: i64 = 0i64;
let mut l1j: i64 = 0i64;
let mut l20i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4j: i64 = 0i64;
let mut l6j: i64 = 0i64;
let mut l8a: Ref = None;
let mut l9j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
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
s0j = l4j;
l6j = s0j;
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/InterruptedException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InterruptedException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_none() { pc = 40; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 1i32;
pc = 41; continue 'run;
}
40 => {
s0i = 0i32;
pc = 41; continue 'run;
}
41 => {
s1a = l8a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 56; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l8a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
56 => {
s0j = l6j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 72; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0j = rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[])?.j();
s1j = l6j;
s0j = s0j.wrapping_add(s1j);
pc = 73; continue 'run;
}
72 => {
s0j = 0i64;
pc = 73; continue 'run;
}
73 => {
l9j = s0j;
s0j = l6j;
s1j = 1000i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 233; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "waitersField", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l11a = s0a.take();
s0a = l11a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 222; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFutureState$Waiter")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c1701::m1, &[Value::R(s1a.clone())])?;
l12a = s0a.take();
pc = 107; continue 'run;
}
107 => {
s0a = l12a.clone();
s1a = l11a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$Waiter", "setNext", "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l11a.clone();
s2a = l12a.clone();
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 208; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l0a.clone();
s1j = l6j;
rt.init("com/google/common/util/concurrent/OverflowAvoidingLockSupport").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1895::m1, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i == 0 { pc = 151; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l0a.clone();
s1a = l12a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/lang/InterruptedException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InterruptedException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
151 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_none() { pc = 166; continue 'run; }
pc = 162; continue 'run;
}
162 => {
s0i = 1i32;
pc = 167; continue 'run;
}
166 => {
s0i = 0i32;
pc = 167; continue 'run;
}
167 => {
s1a = l8a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 182; continue 'run; }
pc = 176; continue 'run;
}
176 => {
s0a = l8a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
182 => {
s0j = l9j;
s1j = rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[])?.j();
s0j = s0j.wrapping_sub(s1j);
l6j = s0j;
s0j = l6j;
s1j = 1000i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 125; continue 'run; }
pc = 199; continue 'run;
}
199 => {
s0a = l0a.clone();
s1a = l12a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 233; continue 'run;
}
208 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "waitersField", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l11a = s0a.take();
s0a = l11a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 107; continue 'run; }
pc = 222; continue 'run;
}
222 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
233 => {
s0j = l6j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 296; continue 'run; }
pc = 240; continue 'run;
}
240 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_none() { pc = 255; continue 'run; }
pc = 251; continue 'run;
}
251 => {
s0i = 1i32;
pc = 256; continue 'run;
}
255 => {
s0i = 0i32;
pc = 256; continue 'run;
}
256 => {
s1a = l8a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 271; continue 'run; }
pc = 265; continue 'run;
}
265 => {
s0a = l8a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
271 => {
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i == 0 { pc = 285; continue 'run; }
pc = 277; continue 'run;
}
277 => {
s0a = rt.new_object("java/lang/InterruptedException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InterruptedException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
285 => {
s0j = l9j;
s1j = rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[])?.j();
s0j = s0j.wrapping_sub(s1j);
l6j = s0j;
pc = 233; continue 'run;
}
296 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l12a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Waited "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1j = l1j;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
s0j = l6j;
s1j = 1000i64;
s0j = s0j.wrapping_add(s1j);
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 578; continue 'run; }
pc = 364; continue 'run;
}
364 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" (plus "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
s0j = l6j;
s0j = s0j.wrapping_neg();
l14j = s0j;
s0a = l3a.clone();
s1j = l14j;
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "convert", "(JLjava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.j();
l16j = s0j;
s0j = l14j;
s1a = l3a.clone();
s2j = l16j;
s1j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toNanos", "(J)J", &[Value::R(s1a.clone()), Value::J(s2j)])?.j();
s0j = s0j.wrapping_sub(s1j);
l18j = s0j;
s0j = l16j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 429; continue 'run; }
pc = 420; continue 'run;
}
420 => {
s0j = l18j;
s1j = 1000i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 433; continue 'run; }
pc = 429; continue 'run;
}
429 => {
s0i = 1i32;
pc = 434; continue 'run;
}
433 => {
s0i = 0i32;
pc = 434; continue 'run;
}
434 => {
l20i = s0i;
s0j = l16j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 524; continue 'run; }
pc = 443; continue 'run;
}
443 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1j = l16j;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l12a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
s0i = l20i;
if s0i == 0 { pc = 502; continue 'run; }
pc = 480; continue 'run;
}
480 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(","));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
pc = 502; continue 'run;
}
502 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
pc = 524; continue 'run;
}
524 => {
s0i = l20i;
if s0i == 0 { pc = 556; continue 'run; }
pc = 529; continue 'run;
}
529 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1j = l18j;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = Some(rt.intern(" nanoseconds "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
pc = 556; continue 'run;
}
556 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("delay)"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
pc = 578; continue 'run;
}
578 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 613; continue 'run; }
pc = 585; continue 'run;
}
585 => {
s0a = rt.new_object("java/util/concurrent/TimeoutException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l13a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" but future completed as timeout expired"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/concurrent/TimeoutException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
613 => {
s0a = rt.new_object("java/util/concurrent/TimeoutException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l13a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" for "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l11a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/concurrent/TimeoutException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/InterruptedException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InterruptedException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = 1i32;
pc = 28; continue 'run;
}
27 => {
s0i = 0i32;
pc = 28; continue 'run;
}
28 => {
s1a = l1a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 41; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "waitersField", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 137; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFutureState$Waiter")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c1701::m1, &[Value::R(s1a.clone())])?;
l3a = s0a.take();
pc = 61; continue 'run;
}
61 => {
s0a = l3a.clone();
s1a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$Waiter", "setNext", "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
rt.invoke(Call::Static, "java/util/concurrent/locks/LockSupport", "park", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone())])?;
s0i = rt.invoke(Call::Static, "java/lang/Thread", "interrupted", "()Z", &[])?.i();
if s0i == 0 { pc = 98; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/lang/InterruptedException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InterruptedException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
98 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 111; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0i = 1i32;
pc = 112; continue 'run;
}
111 => {
s0i = 0i32;
pc = 112; continue 'run;
}
112 => {
s1a = l1a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 75; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
125 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "waitersField", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 61; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "valueField", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m2_library_failureaccess::c0::m0"), &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("guava.concurrent.generate_cancellation_cause"));
s1a = Some(rt.intern("false"));
s0a = match rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/lang/Boolean", "parseBoolean", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
11 => {
l0a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/SecurityException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "putThread", "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Ljava/lang/Thread;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "putNext", "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "casWaiters", "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "gasWaiters", "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "thread", &s0a, Value::R(s1a.clone()))?;
pc = 5; continue 'run;
}
5 => {
s0a = None;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState", "waitersField", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$Waiter", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 20; continue 'run; }
pc = 19; continue 'run;
}
19 => {
return Ok(Value::Void);
}
20 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 81; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l3a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "next", "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", &s0a)?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "thread", "Ljava/lang/Thread;", &s0a)?.r();
if s0a.is_none() { pc = 42; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
l2a = s0a.take();
pc = 75; continue 'run;
}
42 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 62; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l2a.clone();
s1a = l4a.clone();
rt.put_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFutureState$Waiter", "thread", "Ljava/lang/Thread;", &s0a)?.r();
if s0a.is_some() { pc = 75; continue 'run; }
pc = 59; continue 'run;
}
59 => {
pc = 5; continue 'run;
}
62 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l4a.clone();
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 75; continue 'run; }
pc = 72; continue 'run;
}
72 => {
pc = 5; continue 'run;
}
75 => {
s0a = l4a.clone();
l3a = s0a.take();
pc = 20; continue 'run;
}
81 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper", "atomicHelperTypeForTest", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/Object")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s1a.clone())])?;
rt.put_static("com/google/common/util/concurrent/AbstractFutureState", "NULL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/util/concurrent/LazyLogger")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("com/google/common/util/concurrent/AbstractFuture"));
rt.enter(crate::m3_library_guava_33_6_0_jre::c1874::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/common/util/concurrent/AbstractFutureState", "log", Value::R(s0a.clone()))?;
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m9, &[]))?.i();
rt.put_static("com/google/common/util/concurrent/AbstractFutureState", "GENERATE_CANCELLATION_CAUSES", Value::I(s0i))?;
s0a = None;
l1a = s0a.take();
s0a = None;
l2a = s0a.take();
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$VarHandleAtomicHelperMaker", "INSTANCE", "Lcom/google/common/util/concurrent/AbstractFutureState$VarHandleAtomicHelperMaker;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFutureState$VarHandleAtomicHelperMaker", "tryMakeVarHandleAtomicHelper", "()Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = l0a.clone();
if s0a.is_some() { pc = 84; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = match rt.new_object("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = None;
match rt.enter(crate::m3_library_guava_33_6_0_jre::c1697::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l0a = s0a.take();
pc = 84; continue 'run;
}
55 => {
l3a = s0a.take();
s0a = l3a.clone();
l1a = s0a.take();
s0a = match rt.new_object("com/google/common/util/concurrent/AbstractFutureState$AtomicReferenceFieldUpdaterAtomicHelper") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = None;
match rt.enter(crate::m3_library_guava_33_6_0_jre::c1695::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l0a = s0a.take();
pc = 84; continue 'run;
}
70 => {
l4a = s0a.take();
s0a = l4a.clone();
l2a = s0a.take();
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFutureState$SynchronizedHelper")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1696::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l0a = s0a.take();
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
rt.put_static("com/google/common/util/concurrent/AbstractFutureState", "ATOMIC_HELPER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/concurrent/locks/LockSupport"));
l3a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 127; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "log", "Lcom/google/common/util/concurrent/LazyLogger;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/LazyLogger", "get", "()Ljava/util/logging/Logger;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("java/util/logging/Level", "SEVERE", "Ljava/util/logging/Level;")?.r();
s2a = Some(rt.intern("UnsafeAtomicHelper is broken!"));
s3a = l1a.clone();
rt.invoke(Call::Virtual, "java/util/logging/Logger", "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "log", "Lcom/google/common/util/concurrent/LazyLogger;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/LazyLogger", "get", "()Ljava/util/logging/Logger;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("java/util/logging/Level", "SEVERE", "Ljava/util/logging/Level;")?.r();
s2a = Some(rt.intern("AtomicReferenceFieldUpdaterAtomicHelper is broken!"));
s3a = l2a.clone();
rt.invoke(Call::Virtual, "java/util/logging/Logger", "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 127; continue 'run;
}
127 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 55; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 55; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 70; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 70; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFutureState",
    super_name: "com/google/common/util/concurrent/internal/InternalFutureFailureAccess",
    interfaces: &["com/google/common/util/concurrent/ListenableFuture"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "casListeners", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture$Listener;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Z", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gasListeners", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "casValue", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Ljava/lang/Object;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listeners", descriptor: "()Lcom/google/common/util/concurrent/AbstractFuture$Listener;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "releaseWaiters", descriptor: "()V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "blockingGet", descriptor: "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("(JLjava/util/concurrent/TimeUnit;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "blockingGet", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeGenerateCancellationCauses", descriptor: "()Z", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putThread", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Ljava/lang/Thread;)V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putNext", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "casWaiters", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gasWaiters", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x12, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeWaiter", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atomicHelperTypeForTest", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Ljava/lang/Thread;)V", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NULL", descriptor: "Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "log", descriptor: "Lcom/google/common/util/concurrent/LazyLogger;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "GENERATE_CANCELLATION_CAUSES", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "ATOMIC_HELPER", descriptor: "Lcom/google/common/util/concurrent/AbstractFutureState$AtomicHelper;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "valueField", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "listenersField", descriptor: "Lcom/google/common/util/concurrent/AbstractFuture$Listener;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "waitersField", descriptor: "Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "SPIN_THRESHOLD_NANOS", descriptor: "J", is_static: true, constant: Some(Constant::Long(1000)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;", "Lcom/google/j2objc/annotations/ReflectionSupport;"],
    meta: Meta { access: 0x420, signature: Some("<V:Ljava/lang/Object;>Lcom/google/common/util/concurrent/internal/InternalFutureFailureAccess;Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] },
    record: &[],
};
