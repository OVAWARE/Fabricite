#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c722::m1"), descriptor: "()Ljava/util/ArrayList;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Static, "java/util/stream/Collectors", "toCollection", "(Ljava/util/function/Supplier;)Ljava/util/stream/Collector;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m14, &[]))?.i();
l1i = s0i;
s0i = l1i;
if s0i > 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1893::m10"), &[]))?.r();
l2a = s0a.take();
pc = 46; continue 'run;
}
15 => {
s0a = rt.new_object("java/util/concurrent/atomic/AtomicInteger")?;
s1a = s0a.clone(); 
s2i = 1i32;
rt.invoke(Call::Special, "java/util/concurrent/atomic/AtomicInteger", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
s0a = rt.new_object("java/util/concurrent/ForkJoinPool")?;
s1a = s0a.clone(); 
s2i = l1i;
s3a = l0a.clone();
s4a = l3a.clone();
s3a = rt.make_lambda("java/util/concurrent/ForkJoinPool$ForkJoinWorkerThreadFactory", "newThread", "(Ljava/util/concurrent/ForkJoinPool;)Ljava/util/concurrent/ForkJoinWorkerThread;", Target::Mod { code: crate::m11_library_server::c604::m139, descriptor: "(Ljava/lang/String;Ljava/util/concurrent/atomic/AtomicInteger;Ljava/util/concurrent/ForkJoinPool;)Ljava/util/concurrent/ForkJoinWorkerThread;", is_static: true }, vec![Value::R(s3a.clone()), Value::R(s4a.clone())]);
s4a = rt.make_lambda("java/lang/Thread$UncaughtExceptionHandler", "uncaughtException", "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", Target::Mod { code: crate::m11_library_server::c604::m22, descriptor: "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", is_static: true }, vec![]);
s5i = 1i32;
rt.invoke(Call::Special, "java/util/concurrent/ForkJoinPool", "<init>", "(ILjava/util/concurrent/ForkJoinPool$ForkJoinWorkerThreadFactory;Ljava/lang/Thread$UncaughtExceptionHandler;Z)V", &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?;
l2a = s0a.take();
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("net/minecraft/TracingExecutor")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.invoke(Call::Special, "net/minecraft/TracingExecutor", "<init>", "(Ljava/util/concurrent/ExecutorService;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/lang/Runtime", "getRuntime", "()Ljava/lang/Runtime;", &[])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Runtime", "availableProcessors", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s2i = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m15, &[]))?.i();
s0i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m12, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("max.bg.threads"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = l0a.clone();
if s0a.is_none() { pc = 97; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l1i = s0i;
s0i = l1i;
s1i = 1i32;
if s0i < s1i { pc = 29; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l1i;
s1i = 255i32;
if s0i > s1i { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
29 => {
s0a = match rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("Wrong {} property value '{}'. Should be an integer value between 1 and {}."));
s2i = 3i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("max.bg.threads"));
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 1i32;
s5a = l0a.clone();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 2i32;
s5i = 255i32;
s5a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.invoke(Call::Interface, "org/slf4j/Logger", "error", "(Ljava/lang/String;[Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 97; continue 'run;
}
64 => {
l1a = s0a.take();
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("Could not parse {} property value '{}'. Should be an integer value between 1 and {}."));
s2i = 3i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("max.bg.threads"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = l0a.clone();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5i = 255i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.invoke(Call::Interface, "org/slf4j/Logger", "error", "(Ljava/lang/String;[Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 97; continue 'run;
}
97 => {
s0i = 255i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 64; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 64; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/concurrent/atomic/AtomicInteger")?;
s1a = s0a.clone(); 
s2i = 1i32;
rt.invoke(Call::Special, "java/util/concurrent/atomic/AtomicInteger", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = rt.new_object("net/minecraft/TracingExecutor")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
s4i = l1i;
s2a = rt.make_lambda("java/util/concurrent/ThreadFactory", "newThread", "(Ljava/lang/Runnable;)Ljava/lang/Thread;", Target::Mod { code: crate::m11_library_server::c604::m138, descriptor: "(Ljava/lang/String;Ljava/util/concurrent/atomic/AtomicInteger;ZLjava/lang/Runnable;)Ljava/lang/Thread;", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)]);
s2a = rt.invoke(Call::Static, "java/util/concurrent/Executors", "newCachedThreadPool", "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "net/minecraft/TracingExecutor", "<init>", "(Ljava/util/concurrent/ExecutorService;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m68, &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/concurrent/CompletionException"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Throwable", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 17; continue 'run;
}
17 => {
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("Caught exception in thread {}"));
s2a = l0a.clone();
s3a = l1a.clone();
rt.invoke(Call::Interface, "org/slf4j/Logger", "error", "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/ReportedException"));
if s0i == 0 { pc = 49; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/ReportedException")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/ReportedException", "getReport", "()Lnet/minecraft/CrashReport;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 56; continue 'run;
}
49 => {
s0a = l1a.clone();
s1a = Some(rt.intern("Exception on worker thread"));
s0a = rt.invoke(Call::Static, "net/minecraft/CrashReport", "forThrowable", "(Ljava/lang/Throwable;Ljava/lang/String;)Lnet/minecraft/CrashReport;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
pc = 56; continue 'run;
}
56 => {
s0a = l2a.clone();
s1a = Some(rt.intern("ThreadInfo"));
s0a = rt.invoke(Call::Virtual, "net/minecraft/CrashReport", "addCategory", "(Ljava/lang/String;)Lnet/minecraft/CrashReportCategory;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = Some(rt.intern("Name"));
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Thread", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/CrashReportCategory", "setDetail", "(Ljava/lang/String;Ljava/lang/Object;)Lnet/minecraft/CrashReportCategory;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l2a.clone();
rt.init("net/minecraft/util/thread/BlockableEventLoop").and_then(|()| rt.enter(crate::m11_library_server::c1359::m25, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/net/URI")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/net/URI", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/net/URI", "getScheme", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 33; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.new_object("java/net/URISyntaxException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.concat("Missing protocol in URI: \u{1}", &[], &[(b'L', Value::R(s3a.clone()))])?;
rt.invoke(Call::Special, "java/net/URISyntaxException", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
33 => {
s0a = l2a.clone();
s1a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = rt.get_static("net/minecraft/util/Util", "ALLOWED_UNTRUSTED_LINK_PROTOCOLS", "Ljava/util/Set;")?.r();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 68; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = rt.new_object("java/net/URISyntaxException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.concat("Unsupported protocol in URI: \u{1}", &[], &[(b'L', Value::R(s3a.clone()))])?;
rt.invoke(Call::Special, "java/net/URISyntaxException", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("net/minecraft/SharedConstants", "IS_RUNNING_IN_IDE", "Z")?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("Trying to throw a fatal exception, pausing in IDE"));
s2a = l0a.clone();
rt.invoke(Call::Interface, "org/slf4j/Logger", "error", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Throwable", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m70, &[Value::R(s0a.clone())]))?;
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/time/Instant", "now", "()Ljava/time/Instant;", &[])?.r();
l1a = s0a.take();
s0a = rt.get_static("net/minecraft/util/Util", "LOGGER", "Lorg/slf4j/Logger;")?.r();
s1a = Some(rt.intern("Did you remember to set a breakpoint here?"));
rt.invoke(Call::Interface, "org/slf4j/Logger", "warn", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/time/Instant", "now", "()Ljava/time/Instant;", &[])?.r();
s0a = rt.invoke(Call::Static, "java/time/Duration", "between", "(Ljava/time/temporal/Temporal;Ljava/time/temporal/Temporal;)Ljava/time/Duration;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/time/Duration", "toMillis", "()J", &[Value::R(s0a.clone())])?.j();
s1j = 500i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 36; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0i = 1i32;
pc = 37; continue 'run;
}
36 => {
s0i = 0i32;
pc = 37; continue 'run;
}
37 => {
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 51; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.get_static("net/minecraft/util/Util", "thePauser", "Ljava/util/function/Consumer;")?.r();
s1a = l0a.clone();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 51; continue 'run;
}
51 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
s1i = rt.invoke(Call::Interface, "net/minecraft/util/RandomSource", "nextInt", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s1j = s1i as i64;
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "limit", "(J)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "toArray", "()[I", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l1i;
if s0i == s1i { pc = 50; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = l1i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c604::m117, descriptor: "(I)Ljava/lang/String;", is_static: true }, vec![Value::I(s0i)]);
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l1i;
if s0i < s1i { pc = 45; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l3a.clone();
s1a = l2a.clone();
s2i = l1i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m2"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l1i;
if s0i == s1i { pc = 45; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = l1i;
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c604::m115, descriptor: "(I)Ljava/lang/String;", is_static: true }, vec![Value::I(s0i)]);
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l1i;
if s0i < s1i { pc = 40; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2i = 0i32;
s3i = l1i;
s1a = rt.invoke(Call::Interface, "java/util/List", "subList", "(II)Ljava/util/List;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m2"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(calcite_modkit::linked!("m7_library_fastutil::c10497::m9"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m100, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
l3i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l3i;
s1i = 1i32;
if s0i <= s1i { pc = 56; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Interface, "net/minecraft/util/RandomSource", "nextInt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = l0a.clone();
s3i = l4i;
s4a = l0a.clone();
s5i = l3i;
s6i = 1i32;
s5i = s5i.wrapping_sub(s6i);
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s2a = rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
l3i = l3i.wrapping_add(-1i32);
pc = 9; continue 'run;
}
56 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.concat("Input is not a list of \u{1} elements", &[], &[(b'I', Value::I(s0i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.concat("Input is not a list of \u{1} ints", &[], &[(b'I', Value::I(s0i))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m138(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicInteger", "getAndIncrement", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.concat("\u{1}\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
l4a = s0a.take();
s0a = rt.new_object("java/lang/Thread")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l4a.clone();
rt.invoke(Call::Special, "java/lang/Thread", "<init>", "(Ljava/lang/Runnable;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l5a = s0a.take();
s0a = l4a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Static, "com/mojang/jtracy/TracyClient", "setThreadName", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l5a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "java/lang/Thread", "setDaemon", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l5a.clone();
s1a = rt.make_lambda("java/lang/Thread$UncaughtExceptionHandler", "uncaughtException", "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", Target::Mod { code: crate::m11_library_server::c604::m22, descriptor: "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", is_static: true }, vec![]);
rt.invoke(Call::Virtual, "java/lang/Thread", "setUncaughtExceptionHandler", "(Ljava/lang/Thread$UncaughtExceptionHandler;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m139(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicInteger", "getAndIncrement", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.concat("Worker-\u{1}-\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
l3a = s0a.take();
s0a = rt.new_object("net/minecraft/util/Util$2")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l0a.clone();
rt.enter(crate::m11_library_server::c595::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s1a = l3a.clone();
rt.invoke(Call::Virtual, "java/util/concurrent/ForkJoinWorkerThread", "setName", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m140(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m141(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/HexFormat", "of", "()Ljava/util/HexFormat;", &[])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HexFormat", "withUpperCase", "()Ljava/util/HexFormat;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l2i;
s1i = 255i32;
if s0i > s1i { pc = 138; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = l2i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isISOControl", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 130; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l2i;
pc = match s0i { 7i32 => 68, 8i32 => 74, 9i32 => 80, 10i32 => 86, 11i32 => 92, 12i32 => 98, 13i32 => 104, _ => 110 }; continue 'run;
}
68 => {
s0a = Some(rt.intern("\\a"));
pc = 122; continue 'run;
}
74 => {
s0a = Some(rt.intern("\\b"));
pc = 122; continue 'run;
}
80 => {
s0a = Some(rt.intern("\\t"));
pc = 122; continue 'run;
}
86 => {
s0a = Some(rt.intern("\\n"));
pc = 122; continue 'run;
}
92 => {
s0a = Some(rt.intern("\\v"));
pc = 122; continue 'run;
}
98 => {
s0a = Some(rt.intern("\\f"));
pc = 122; continue 'run;
}
104 => {
s0a = Some(rt.intern("\\r"));
pc = 122; continue 'run;
}
110 => {
s0a = l1a.clone();
s1i = l2i;
s1j = s1i as i64;
s2i = 2i32;
s0a = rt.invoke(Call::Virtual, "java/util/HexFormat", "toHexDigits", "(JI)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::J(s1j), Value::I(s2i)])?.r();
s0a = rt.concat("\\x\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
pc = 122; continue 'run;
}
122 => {
l3a = s0a.take();
s0a = l0a.clone();
s1i = l2i;
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/Escapers$Builder", "addEscape", "(CLjava/lang/String;)Lcom/google/common/escape/Escapers$Builder;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
pc = 130; continue 'run;
}
130 => {
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0i = (s0i as u16) as i32;
l2i = s0i;
pc = 9; continue 'run;
}
138 => {
s0a = l0a.clone();
s1i = 92i32;
s2a = Some(rt.intern("\\\\"));
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/Escapers$Builder", "addEscape", "(CLjava/lang/String;)Lcom/google/common/escape/Escapers$Builder;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m142(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("No jar file system provider found"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/file/spi/FileSystemProvider", "getScheme", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("jar"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equalsIgnoreCase", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/util/Util", "timeSource", "Lnet/minecraft/util/TimeSource$NanoTimeSource;")?.r();
s0j = rt.invoke(Call::Interface, "net/minecraft/util/TimeSource$NanoTimeSource", "getAsLong", "()J", &[Value::R(s0a.clone())])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "com/mojang/logging/LogUtils", "getLogger", "()Lorg/slf4j/Logger;", &[])?.r();
rt.put_static("net/minecraft/util/Util", "LOGGER", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("Main"));
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m13, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/util/Util", "BACKGROUND_EXECUTOR", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("IO-Worker-"));
s1i = 0i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m20, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
rt.put_static("net/minecraft/util/Util", "IO_POOL", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("Download-"));
s1i = 1i32;
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m20, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
rt.put_static("net/minecraft/util/Util", "DOWNLOAD_POOL", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("yyyy-MM-dd_HH.mm.ss"));
s1a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Static, "java/time/format/DateTimeFormatter", "ofPattern", "(Ljava/lang/String;Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/Util", "FILENAME_DATE_TIME_FORMATTER", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("http"));
s1a = Some(rt.intern("https"));
s0a = rt.invoke(Call::Static, "java/util/Set", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Set;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
rt.put_static("net/minecraft/util/Util", "ALLOWED_UNTRUSTED_LINK_PROTOCOLS", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("net/minecraft/util/TimeSource$NanoTimeSource", "getAsLong", "()J", Target::Outside { call: Call::Static, owner: "java/lang/System", name: "nanoTime", descriptor: "()J" }, vec![]);
rt.put_static("net/minecraft/util/Util", "timeSource", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("net/minecraft/util/TimeSource$NanoTimeSource", "getAsLong", "()J", Target::Mod { code: crate::m11_library_server::c604::m144, descriptor: "()J", is_static: true }, vec![]);
rt.put_static("net/minecraft/util/Util", "INDIRECT_TIME_SOURCE", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/util/Util$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c592::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/util/Util", "TICKER", Value::R(s0a.clone()))?;
s0a = rt.new_object("java/util/UUID")?;
s1a = s0a.clone(); 
s2j = 0i64;
s3j = 0i64;
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
rt.put_static("net/minecraft/util/Util", "NIL_UUID", Value::R(s0a.clone()))?;
s0a = rt.invoke(Call::Static, "java/nio/file/spi/FileSystemProvider", "installedProviders", "()Ljava/util/List;", &[])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m11_library_server::c604::m143, descriptor: "(Ljava/nio/file/spi/FileSystemProvider;)Z", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "findFirst", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c604::m142, descriptor: "()Ljava/lang/IllegalStateException;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseThrow", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/nio/file/spi/FileSystemProvider")?;
rt.put_static("net/minecraft/util/Util", "ZIP_FILE_SYSTEM_PROVIDER", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/common/escape/Escapers").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1158::m2"), &[]))?.r();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c604::m141, descriptor: "(Lcom/google/common/escape/Escapers$Builder;)V", is_static: true }, vec![]);
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/escape/Escapers$Builder")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/Escapers$Builder", "build", "()Lcom/google/common/escape/Escaper;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/util/Util", "CONTROL_CHARACTER_ESCAPER", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c604::m140, descriptor: "(Ljava/lang/String;)V", is_static: true }, vec![]);
rt.put_static("net/minecraft/util/Util", "thePauser", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/Util",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toMap", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Ljava/util/stream/Collector<Ljava/util/Map$Entry<+TK;+TV;>;*Ljava/util/Map<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMutableList", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Ljava/util/stream/Collector<TT;*Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getPropertyName", descriptor: "(Lnet/minecraft/world/level/block/state/properties/Property;Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/Comparable<TT;>;>(Lnet/minecraft/world/level/block/state/properties/Property<TT;>;Ljava/lang/Object;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeDescriptionId", descriptor: "(Ljava/lang/String;Lnet/minecraft/resources/Identifier;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "timeSource", descriptor: "()Lnet/minecraft/util/TimeSource$NanoTimeSource;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTimeSource", descriptor: "(Lnet/minecraft/util/TimeSource$NanoTimeSource;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shutdownTimeSource", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMillis", descriptor: "()J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNanos", descriptor: "()J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEpochMillis", descriptor: "()J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toMillis", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFilenameFormattedDateTime", descriptor: "()Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeExecutor", descriptor: "(Ljava/lang/String;)Lnet/minecraft/TracingExecutor;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxAllowedExecutorThreads", descriptor: "()I", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMaxThreads", descriptor: "()I", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "backgroundExecutor", descriptor: "()Lnet/minecraft/TracingExecutor;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ioPool", descriptor: "()Lnet/minecraft/TracingExecutor;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nonCriticalIoPool", descriptor: "()Lnet/minecraft/TracingExecutor;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shutdownExecutors", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeIoExecutor", descriptor: "(Ljava/lang/String;Z)Lnet/minecraft/TracingExecutor;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "throwAsRuntime", descriptor: "(Ljava/lang/Throwable;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onThreadException", descriptor: "(Ljava/lang/Thread;Ljava/lang/Throwable;)V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fetchChoiceType", descriptor: "(Lcom/mojang/datafixers/DSL$TypeReference;Ljava/lang/String;)Lcom/mojang/datafixers/types/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/mojang/datafixers/DSL$TypeReference;Ljava/lang/String;)Lcom/mojang/datafixers/types/Type<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "doFetchChoiceType", descriptor: "(Lcom/mojang/datafixers/DSL$TypeReference;Ljava/lang/String;)Lcom/mojang/datafixers/types/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/mojang/datafixers/DSL$TypeReference;Ljava/lang/String;)Lcom/mojang/datafixers/types/Type<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "runNamed", descriptor: "(Ljava/lang/Runnable;Ljava/lang/String;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRegisteredName", descriptor: "(Lnet/minecraft/core/Registry;Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lnet/minecraft/core/Registry<TT;>;TT;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "()Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOf", descriptor: "([Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "allOf", descriptor: "(Ljava/util/List;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/function/Predicate<-TT;>;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "()Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "([Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/util/function/Predicate<-TT;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "anyOf", descriptor: "(Ljava/util/List;)Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/function/Predicate<-TT;>;>;)Ljava/util/function/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isSymmetrical", descriptor: "(IILjava/util/List;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(IILjava/util/List<TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "growByHalf", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "localizedDateFormatter", descriptor: "(Ljava/time/format/FormatStyle;)Ljava/time/format/DateTimeFormatter;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dumpThreadInfo", descriptor: "()[Ljava/lang/management/ThreadInfo;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPlatform", descriptor: "()Lnet/minecraft/util/Util$OS;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAarch64", descriptor: "()Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAppleSiliconMac", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseAndValidateUntrustedUri", descriptor: "(Ljava/lang/String;)Ljava/net/URI;", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findNextInIterable", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "findPreviousInIterable", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "make", descriptor: "(Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Supplier<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "make", descriptor: "(Ljava/lang/Object;Ljava/util/function/Consumer;)Ljava/lang/Object;", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;Ljava/util/function/Consumer<-TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeEnumMap", descriptor: "(Ljava/lang/Class;Ljava/util/function/Function;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Enum<TK;>;V:Ljava/lang/Object;>(Ljava/lang/Class<TK;>;Ljava/util/function/Function<TK;TV;>;)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapValues", descriptor: "(Ljava/util/Map;Ljava/util/function/Function;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V1:Ljava/lang/Object;V2:Ljava/lang/Object;>(Ljava/util/Map<TK;TV1;>;Ljava/util/function/Function<-TV1;TV2;>;)Ljava/util/Map<TK;TV2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapValuesLazy", descriptor: "(Ljava/util/Map;Lcom/google/common/base/Function;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V1:Ljava/lang/Object;V2:Ljava/lang/Object;>(Ljava/util/Map<TK;TV1;>;Lcom/google/common/base/Function<TV1;TV2;>;)Ljava/util/Map<TK;TV2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allOfEnumExcept", descriptor: "(Ljava/lang/Enum;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Enum<TT;>;>(TT;)Ljava/util/Set<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sequence", descriptor: "(Ljava/util/List;)Ljava/util/concurrent/CompletableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/concurrent/CompletableFuture<TV;>;>;)Ljava/util/concurrent/CompletableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sequenceFailFast", descriptor: "(Ljava/util/List;)Ljava/util/concurrent/CompletableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/concurrent/CompletableFuture<+TV;>;>;)Ljava/util/concurrent/CompletableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sequenceFailFastAndCancel", descriptor: "(Ljava/util/List;)Ljava/util/concurrent/CompletableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/concurrent/CompletableFuture<+TV;>;>;)Ljava/util/concurrent/CompletableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fallibleSequence", descriptor: "(Ljava/util/List;Ljava/util/function/Consumer;)Ljava/util/concurrent/CompletableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/concurrent/CompletableFuture<+TV;>;>;Ljava/util/function/Consumer<Ljava/lang/Throwable;>;)Ljava/util/concurrent/CompletableFuture<Ljava/util/List<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifElse", descriptor: "(Ljava/util/Optional;Ljava/util/function/Consumer;Ljava/lang/Runnable;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Optional<TT;>;Ljava/util/function/Consumer<TT;>;Ljava/lang/Runnable;)Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "(Ljava/util/function/Supplier;Ljava/util/function/Supplier;)Ljava/util/function/Supplier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Supplier<TT;>;Ljava/util/function/Supplier<Ljava/lang/String;>;)Ljava/util/function/Supplier<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "(Ljava/lang/Runnable;Ljava/util/function/Supplier;)Ljava/lang/Runnable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Runnable;Ljava/util/function/Supplier<Ljava/lang/String;>;)Ljava/lang/Runnable;"), annotations: &[] }, default: None },
        MethodInfo { name: "logAndPauseIfInIde", descriptor: "(Ljava/lang/String;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "logAndPauseIfInIde", descriptor: "(Ljava/lang/String;Ljava/lang/Throwable;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pauseInIde", descriptor: "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", is_static: true, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Throwable;>(TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPause", descriptor: "(Ljava/util/function/Consumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "doPause", descriptor: "(Ljava/lang/String;)V", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "describeError", descriptor: "(Ljava/lang/Throwable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRandom", descriptor: "([Ljava/lang/Object;Lnet/minecraft/util/RandomSource;)Ljava/lang/Object;", is_static: true, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Lnet/minecraft/util/RandomSource;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getRandom", descriptor: "([ILnet/minecraft/util/RandomSource;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRandom", descriptor: "(Ljava/util/List;Lnet/minecraft/util/RandomSource;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;Lnet/minecraft/util/RandomSource;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getRandomSafe", descriptor: "(Ljava/util/List;Lnet/minecraft/util/RandomSource;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;Lnet/minecraft/util/RandomSource;)Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createRenamer", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;[Ljava/nio/file/CopyOption;)Ljava/util/function/BooleanSupplier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createDeleter", descriptor: "(Ljava/nio/file/Path;)Ljava/util/function/BooleanSupplier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFileDeletedCheck", descriptor: "(Ljava/nio/file/Path;)Ljava/util/function/BooleanSupplier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFileCreatedCheck", descriptor: "(Ljava/nio/file/Path;)Ljava/util/function/BooleanSupplier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "executeInSequence", descriptor: "([Ljava/util/function/BooleanSupplier;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "runWithRetries", descriptor: "(ILjava/lang/String;[Ljava/util/function/BooleanSupplier;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeMoveFile", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;[Ljava/nio/file/CopyOption;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeReplaceFile", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;Ljava/nio/file/Path;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeReplaceOrMoveFile", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;Ljava/nio/file/Path;Z)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offsetByCodepoints", descriptor: "(Ljava/lang/String;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prefix", descriptor: "(Ljava/lang/String;Ljava/util/function/Consumer;)Ljava/util/function/Consumer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;Ljava/util/function/Consumer<Ljava/lang/String;>;)Ljava/util/function/Consumer<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fixedSize", descriptor: "(Ljava/util/stream/IntStream;I)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/stream/IntStream;I)Lcom/mojang/serialization/DataResult<[I>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fixedSize", descriptor: "(Ljava/util/stream/LongStream;I)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/stream/LongStream;I)Lcom/mojang/serialization/DataResult<[J>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fixedSize", descriptor: "(Ljava/util/List;I)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;I)Lcom/mojang/serialization/DataResult<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "startTimerHackThread", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyBetweenDirs", descriptor: "(Ljava/nio/file/Path;Ljava/nio/file/Path;Ljava/nio/file/Path;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sanitizeName", descriptor: "(Ljava/lang/String;Lnet/minecraft/CharPredicate;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleKeyCache", descriptor: "(Ljava/util/function/Function;)Lnet/minecraft/util/SingleKeyCache;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<TK;TV;>;)Lnet/minecraft/util/SingleKeyCache<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "memoize", descriptor: "(Ljava/util/function/Function;)Ljava/util/function/Function;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/function/Function<TT;TR;>;)Ljava/util/function/Function<TT;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "memoize", descriptor: "(Ljava/util/function/BiFunction;)Ljava/util/function/BiFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;U:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/function/BiFunction<TT;TU;TR;>;)Ljava/util/function/BiFunction<TT;TU;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toShuffledList", descriptor: "(Ljava/util/stream/Stream;Lnet/minecraft/util/RandomSource;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/stream/Stream<TT;>;Lnet/minecraft/util/RandomSource;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toShuffledList", descriptor: "(Ljava/util/stream/IntStream;Lnet/minecraft/util/RandomSource;)Lit/unimi/dsi/fastutil/ints/IntArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffledCopy", descriptor: "([Ljava/lang/Object;Lnet/minecraft/util/RandomSource;)Ljava/util/List;", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;Lnet/minecraft/util/RandomSource;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "shuffledCopy", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectArrayList;Lnet/minecraft/util/RandomSource;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectArrayList<TT;>;Lnet/minecraft/util/RandomSource;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "(Ljava/util/List;Lnet/minecraft/util/RandomSource;)V", is_static: true, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;Lnet/minecraft/util/RandomSource;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "blockUntilDone", descriptor: "(Ljava/util/function/Function;)Ljava/util/concurrent/CompletableFuture;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<Ljava/util/concurrent/Executor;Ljava/util/concurrent/CompletableFuture<TT;>;>;)Ljava/util/concurrent/CompletableFuture<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "blockUntilDone", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<Ljava/util/concurrent/Executor;TT;>;Ljava/util/function/Predicate<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "createIndexLookup", descriptor: "(Ljava/util/List;)Ljava/util/function/ToIntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;)Ljava/util/function/ToIntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createIndexIdentityLookup", descriptor: "(Ljava/util/List;)Ljava/util/function/ToIntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;)Ljava/util/function/ToIntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeAndReadTypedOrThrow", descriptor: "(Lcom/mojang/datafixers/Typed;Lcom/mojang/datafixers/types/Type;Ljava/util/function/UnaryOperator;)Lcom/mojang/datafixers/Typed;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;>(Lcom/mojang/datafixers/Typed<TA;>;Lcom/mojang/datafixers/types/Type<TB;>;Ljava/util/function/UnaryOperator<Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/datafixers/Typed<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readTypedOrThrow", descriptor: "(Lcom/mojang/datafixers/types/Type;Lcom/mojang/serialization/Dynamic;)Lcom/mojang/datafixers/Typed;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/datafixers/types/Type<TT;>;Lcom/mojang/serialization/Dynamic<*>;)Lcom/mojang/datafixers/Typed<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readTypedOrThrow", descriptor: "(Lcom/mojang/datafixers/types/Type;Lcom/mojang/serialization/Dynamic;Z)Lcom/mojang/datafixers/Typed;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/datafixers/types/Type<TT;>;Lcom/mojang/serialization/Dynamic<*>;Z)Lcom/mojang/datafixers/Typed<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyAndAdd", descriptor: "(Ljava/util/List;Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;TT;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyAndAdd", descriptor: "(Ljava/util/List;[Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;[TT;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyAndAdd", descriptor: "(Ljava/lang/Object;Ljava/util/List;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;Ljava/util/List<TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/Collection;Ljava/util/Collection;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<TT;>;Ljava/util/Collection<TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/util/Collection;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/util/Collection<TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyAndPut", descriptor: "(Ljava/util/Map;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;TK;TV;)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sanitizeName$0", descriptor: "(Lnet/minecraft/CharPredicate;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fixedSize$2", descriptor: "(I)Ljava/lang/String;", is_static: true, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fixedSize$1", descriptor: "(I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fixedSize$0", descriptor: "(I)Ljava/lang/String;", is_static: true, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$prefix$0", descriptor: "(Ljava/util/function/Consumer;Ljava/lang/String;Ljava/lang/String;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fallibleSequence$1", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectArrayList;Ljava/lang/Void;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$fallibleSequence$0", descriptor: "(Ljava/util/function/Consumer;Lit/unimi/dsi/fastutil/objects/ObjectArrayList;ILjava/lang/Object;Ljava/lang/Throwable;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sequenceFailFastAndCancel$0", descriptor: "(Ljava/util/concurrent/CompletableFuture;Ljava/util/List;Ljava/lang/Throwable;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sequence$0", descriptor: "(Ljava/util/List;Ljava/lang/Void;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mapValues$0", descriptor: "(Ljava/util/function/Function;Ljava/util/Map$Entry;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$6", descriptor: "(I)[Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$5", descriptor: "([Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$4", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$3", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$2", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$1", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$anyOf$0", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$6", descriptor: "(I)[Ljava/util/function/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$5", descriptor: "([Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$4", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$3", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$2", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$1", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Predicate;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$allOf$0", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$makeIoExecutor$0", descriptor: "(Ljava/lang/String;Ljava/util/concurrent/atomic/AtomicInteger;ZLjava/lang/Runnable;)Ljava/lang/Thread;", is_static: true, code: Some(m138 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$makeExecutor$0", descriptor: "(Ljava/lang/String;Ljava/util/concurrent/atomic/AtomicInteger;Ljava/util/concurrent/ForkJoinPool;)Ljava/util/concurrent/ForkJoinWorkerThread;", is_static: true, code: Some(m139 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Ljava/lang/String;)V", is_static: true, code: Some(m140 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Lcom/google/common/escape/Escapers$Builder;)V", is_static: true, code: Some(m141 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "()Ljava/lang/IllegalStateException;", is_static: true, code: Some(m142 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/nio/file/spi/FileSystemProvider;)Z", is_static: true, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "()J", is_static: true, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "LOGGER", descriptor: "Lorg/slf4j/Logger;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_MAX_THREADS", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_SAFE_FILE_OPERATION_RETRIES", descriptor: "I", is_static: true, constant: Some(Constant::Int(10)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_THREADS_SYSTEM_PROPERTY", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("max.bg.threads")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BACKGROUND_EXECUTOR", descriptor: "Lnet/minecraft/TracingExecutor;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "IO_POOL", descriptor: "Lnet/minecraft/TracingExecutor;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DOWNLOAD_POOL", descriptor: "Lnet/minecraft/TracingExecutor;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FILENAME_DATE_TIME_FORMATTER", descriptor: "Ljava/time/format/DateTimeFormatter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LINEAR_LOOKUP_THRESHOLD", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ALLOWED_UNTRUSTED_LINK_PROTOCOLS", descriptor: "Ljava/util/Set;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Set<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "NANOS_PER_MILLI", descriptor: "J", is_static: true, constant: Some(Constant::Long(1000000)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MILLIS_PER_SECOND", descriptor: "J", is_static: true, constant: Some(Constant::Long(1000)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "timeSource", descriptor: "Lnet/minecraft/util/TimeSource$NanoTimeSource;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "INDIRECT_TIME_SOURCE", descriptor: "Lnet/minecraft/util/TimeSource$NanoTimeSource;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TICKER", descriptor: "Lcom/google/common/base/Ticker;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NIL_UUID", descriptor: "Ljava/util/UUID;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ZIP_FILE_SYSTEM_PROVIDER", descriptor: "Ljava/nio/file/spi/FileSystemProvider;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CONTROL_CHARACTER_ESCAPER", descriptor: "Lcom/google/common/escape/Escaper;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "thePauser", descriptor: "Ljava/util/function/Consumer;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: Some("Ljava/util/function/Consumer<Ljava/lang/String;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
