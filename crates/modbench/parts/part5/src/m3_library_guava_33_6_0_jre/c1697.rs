#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1694::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITER_THREAD_OFFSET", "J")?.j();
s3a = l2a.clone();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putObject", "(Ljava/lang/Object;JLjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?;
return Ok(Value::Void);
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
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITER_NEXT_OFFSET", "J")?.j();
s3a = l2a.clone();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putObject", "(Ljava/lang/Object;JLjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITERS_OFFSET", "J")?.j();
s3a = l2a.clone();
s4a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "compareAndSwapObject", "(Ljava/lang/Object;JLjava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "LISTENERS_OFFSET", "J")?.j();
s3a = l2a.clone();
s4a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "compareAndSwapObject", "(Ljava/lang/Object;JLjava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
return Ok(Value::I(s0i));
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
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "LISTENERS_OFFSET", "J")?.j();
s3a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getAndSetObject", "(Ljava/lang/Object;JLjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Listener")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITERS_OFFSET", "J")?.j();
s3a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getAndSetObject", "(Ljava/lang/Object;JLjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFutureState$Waiter")?;
return Ok(Value::R(s0a.clone()));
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
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "VALUE_OFFSET", "J")?.j();
s3a = l2a.clone();
s4a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "compareAndSwapObject", "(Ljava/lang/Object;JLjava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = Some(rt.intern("UnsafeAtomicHelper"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1697::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("sun/misc/Unsafe"));
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 62; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l4a.clone();
s1a = None;
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 56; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "cast", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "sun/misc/Unsafe")?;
return Ok(Value::R(s0a.clone()));
}
56 => {
l3i = l3i.wrapping_add(1i32);
pc = 13; continue 'run;
}
62 => {
s0a = rt.new_object("java/lang/NoSuchFieldError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("the Unsafe"));
rt.invoke(Call::Special, "java/lang/NoSuchFieldError", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l0a = s0a.take();
s0a = match rt.invoke(Call::Static, "sun/misc/Unsafe", "getUnsafe", "()Lsun/misc/Unsafe;", &[]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l0a = s0a.take();
pc = 80; continue 'run;
}
9 => {
l1a = s0a.take();
s0a = rt.make_lambda("java/security/PrivilegedExceptionAction", "run", "()Ljava/lang/Object;", Target::Mod { code: crate::m3_library_guava_33_6_0_jre::c1697::m10, descriptor: "()Lsun/misc/Unsafe;", is_static: true }, vec![]);
l2a = s0a.take();
s0a = Some(rt.intern("java.security.AccessController"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("doPrivileged"));
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/security/PrivilegedExceptionAction"));
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = None;
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = l2a.clone();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "sun/misc/Unsafe") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l0a = s0a.take();
pc = 65; continue 'run;
}
54 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "java/security/PrivilegedExceptionAction", "run", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "sun/misc/Unsafe") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
l0a = s0a.take();
pc = 65; continue 'run;
}
65 => {
pc = 80; continue 'run;
}
68 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Could not initialize intrinsics"));
s3a = l2a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
80 => {
s0a = Some(Obj::class("com/google/common/util/concurrent/AbstractFutureState"));
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("waitersField"));
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITERS_OFFSET", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("listenersField"));
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "LISTENERS_OFFSET", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("valueField"));
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "VALUE_OFFSET", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l0a.clone();
s1a = Some(Obj::class("com/google/common/util/concurrent/AbstractFutureState$Waiter"));
s2a = Some(rt.intern("thread"));
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITER_THREAD_OFFSET", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l0a.clone();
s1a = Some(Obj::class("com/google/common/util/concurrent/AbstractFutureState$Waiter"));
s2a = Some(rt.intern("next"));
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.j();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "WAITER_NEXT_OFFSET", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l0a.clone();
match rt.put_static("com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper", "UNSAFE", Value::R(s0a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 167; continue 'run;
}
157 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
167 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/SecurityException") { s0a = Some(thrown.0); pc = 9; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 54; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldException") { s0a = Some(thrown.0); pc = 157; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFutureState$UnsafeAtomicHelper",
    super_name: "com/google/common/util/concurrent/AbstractFutureState$AtomicHelper",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putThread", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Ljava/lang/Thread;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putNext", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "casWaiters", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "casListeners", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFuture$Listener;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Lcom/google/common/util/concurrent/AbstractFuture$Listener;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "gasListeners", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;"), annotations: &[] }, default: None },
        MethodInfo { name: "gasWaiters", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;)Lcom/google/common/util/concurrent/AbstractFutureState$Waiter;"), annotations: &[] }, default: None },
        MethodInfo { name: "casValue", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState;Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/AbstractFutureState<*>;Ljava/lang/Object;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "atomicHelperTypeForTest", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/AbstractFutureState$1;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "()Lsun/misc/Unsafe;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNSAFE", descriptor: "Lsun/misc/Unsafe;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "LISTENERS_OFFSET", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "WAITERS_OFFSET", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "VALUE_OFFSET", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "WAITER_THREAD_OFFSET", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "WAITER_NEXT_OFFSET", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
