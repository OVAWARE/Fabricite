#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractCatchingFuture$CatchingFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1681::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l3a.clone();
s3a = l4a.clone();
s2a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1893::m26"), &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractCatchingFuture$AsyncCatchingFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1680::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l3a.clone();
s3a = l4a.clone();
s2a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1893::m26"), &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l4a.clone();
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
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1834::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/util/concurrent/ListenableFuture")?;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", "Ljava/lang/Class;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", "Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = 1i32;
pc = 24; continue 'run;
}
23 => {
s0i = 0i32;
pc = 24; continue 'run;
}
24 => {
s1a = l2a.clone();
if s1a.is_some() { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s1i = 1i32;
pc = 33; continue 'run;
}
32 => {
s1i = 0i32;
pc = 33; continue 'run;
}
33 => {
s0i = s0i | s1i;
s1a = l3a.clone();
if s1a.is_some() { pc = 42; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s1i = 1i32;
pc = 43; continue 'run;
}
42 => {
s1i = 0i32;
pc = 43; continue 'run;
}
43 => {
s0i = s0i | s1i;
if s0i != 0 { pc = 54; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "isCancelled", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 54; continue 'run;
}
54 => {
return Ok(Value::Void);
}
55 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = None;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/internal/InternalFutureFailureAccess"));
if s0i == 0 { pc = 82; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l1a.clone();
s0a = match rt.check_cast(s0a.take(), "com/google/common/util/concurrent/internal/InternalFutureFailureAccess") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.init("com/google/common/util/concurrent/internal/InternalFutures").and_then(|()| rt.enter(calcite_modkit::linked!("m2_library_failureaccess::c1::m0"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
pc = 82; continue 'run;
}
82 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 93; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l1a.clone();
s0a = match rt.init("com/google/common/util/concurrent/Futures").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1854::m29"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 93; continue 'run;
}
93 => {
pc = 170; continue 'run;
}
96 => {
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/ExecutionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 161; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Future type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" threw "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" without a cause"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
pc = 161; continue 'run;
}
161 => {
pc = 170; continue 'run;
}
164 => {
l6a = s0a.take();
s0a = l6a.clone();
l5a = s0a.take();
pc = 170; continue 'run;
}
170 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 186; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.init("com/google/common/util/concurrent/NullnessCasts").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1894::m0"), &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "set", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
186 => {
s0a = l5a.clone();
s1a = l2a.clone();
s0i = rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1899::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 202; continue 'run; }
pc = 195; continue 'run;
}
195 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "setFuture", "(Lcom/google/common/util/concurrent/ListenableFuture;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
202 => {
s0a = l5a.clone();
l6a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l6a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "doFallback", "(Ljava/lang/Object;Ljava/lang/Throwable;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l7a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", &s0a, Value::R(s1a.clone()))?;
pc = 268; continue 'run;
}
228 => {
l8a = s0a.take();
s0a = l8a.clone();
match rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1899::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l0a.clone();
s1a = l8a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
253 => {
l9a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", &s0a, Value::R(s1a.clone()))?;
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
268 => {
s0a = l0a.clone();
s1a = l7a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "setResult", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 96; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 164; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 228; continue 'run; } s0a = Some(thrown.0); pc = 253; continue 'run; }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 253; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractCatchingFuture", "maybePropagateCancellationTo", "(Ljava/util/concurrent/Future;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "exceptionType", "Ljava/lang/Class;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractCatchingFuture", "fallback", "Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1692::m24"), &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = Some(rt.intern(""));
l5a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 55; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("inputFuture=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("], "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 55; continue 'run;
}
55 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 102; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 102; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("exceptionType=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("], fallback=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
102 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 128; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
128 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractCatchingFuture",
    super_name: "com/google/common/util/concurrent/FluentFuture$TrustedFuture",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Class;Lcom/google/common/base/Function;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Throwable;>(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;Ljava/lang/Class<TX;>;Lcom/google/common/base/Function<-TX;+TV;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAsync", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Class;Lcom/google/common/util/concurrent/AsyncFunction;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<X:Ljava/lang/Throwable;V:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;Ljava/lang/Class<TX;>;Lcom/google/common/util/concurrent/AsyncFunction<-TX;+TV;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Class;Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;Ljava/lang/Class<TX;>;TF;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doFallback", descriptor: "(Ljava/lang/Object;Ljava/lang/Throwable;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TF;TX;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "setResult", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "afterDone", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pendingToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "inputFuture", descriptor: "Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "exceptionType", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/lang/Class<TX;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "fallback", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("TF;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x420, signature: Some("<V:Ljava/lang/Object;X:Ljava/lang/Throwable;F:Ljava/lang/Object;T:Ljava/lang/Object;>Lcom/google/common/util/concurrent/FluentFuture$TrustedFuture<TV;>;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
