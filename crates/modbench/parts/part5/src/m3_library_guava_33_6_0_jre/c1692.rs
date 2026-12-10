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
rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m8, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s2a = l3a.clone();
s0a = rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m5, &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 1i32;
pc = 14; continue 'run;
}
13 => {
s0i = 0i32;
pc = 14; continue 'run;
}
14 => {
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
s0i = s0i | s1i;
if s0i == 0 { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Cannot get() on a pending future."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
32 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Cancellation"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture$Cancellation", "newCancellationException", "()Ljava/util/concurrent/CancellationException;", &[Value::R(s0a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Failure"));
if s0i == 0 { pc = 30; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Failure")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture$Failure", "newExecutionException", "()Ljava/util/concurrent/ExecutionException;", &[Value::R(s0a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
30 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m5, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "NULL", "Ljava/lang/Object;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.init("com/google/common/util/concurrent/NullnessCasts").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1894::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
l1a = s0a.take();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 1i32;
pc = 14; continue 'run;
}
13 => {
s0i = 0i32;
pc = 14; continue 'run;
}
14 => {
s1a = l1a.clone();
s1i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s1a.clone())]))?.i();
s0i = s0i & s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Cancellation"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
if s0a.is_some() { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 1i32;
pc = 16; continue 'run;
}
15 => {
s0i = 0i32;
pc = 16; continue 'run;
}
16 => {
s1a = l2a.clone();
s1i = i32::from(rt.instance_of(&s1a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
s0i = s0i | s1i;
if s0i == 0 { pc = 182; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "GENERATE_CANCELLATION_CAUSES", "Z")?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = l1i;
s3a = rt.new_object("java/util/concurrent/CancellationException")?;
s4a = s3a.clone(); 
s5a = Some(rt.intern("Future.cancel() was called."));
rt.invoke(Call::Special, "java/util/concurrent/CancellationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1685::m0"), &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 66; continue 'run;
}
50 => {
s0i = l1i;
if s0i == 0 { pc = 60; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_INTERRUPTED", "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;")?.r();
pc = 63; continue 'run;
}
60 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_CANCELLED", "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;")?.r();
pc = 63; continue 'run;
}
63 => {
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
66 => {
l4a = s0a.take();
s0a = l0a.clone();
l5a = s0a.take();
pc = 71; continue 'run;
}
71 => {
s0a = l5a.clone();
s1a = l2a.clone();
s2a = l4a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 166; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = 1i32;
l3i = s0i;
s0a = l5a.clone();
s1i = l1i;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m18, &[Value::R(s0a.clone()), Value::I(s1i)]))?;
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
if s0i == 0 { pc = 182; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture")?;
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Trusted"));
if s0i == 0 { pc = 154; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture")?;
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 135; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0i = 1i32;
pc = 136; continue 'run;
}
135 => {
s0i = 0i32;
pc = 136; continue 'run;
}
136 => {
s1a = l2a.clone();
s1i = i32::from(rt.instance_of(&s1a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
s0i = s0i | s1i;
if s0i == 0 { pc = 151; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0a = l7a.clone();
l5a = s0a.take();
pc = 71; continue 'run;
}
151 => {
pc = 163; continue 'run;
}
154 => {
s0a = l6a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 163; continue 'run;
}
163 => {
pc = 182; continue 'run;
}
166 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m6, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 179; continue 'run;
}
179 => {
pc = 182; continue 'run;
}
182 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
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

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Cancellation"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s0i = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "wasInterrupted", "Z", &s0a)?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 1i32;
pc = 27; continue 'run;
}
26 => {
s0i = 0i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("Runnable was null."));
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m52"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = l2a.clone();
s1a = Some(rt.intern("Executor was null."));
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m52"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 73; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "listeners", "()Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Listener", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 73; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Listener")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1689::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l4a = s0a.take();
pc = 44; continue 'run;
}
44 => {
s0a = l4a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/util/concurrent/AbstractFuture$Listener", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "casListeners", "(Lcom/google/common/util/concurrent/AbstractFuture$Listener;Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 60; continue 'run;
}
60 => {
return Ok(Value::Void);
}
61 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "listeners", "()Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Listener", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l1a.clone();
s1a = l2a.clone();
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m29, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m30, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = None;
s2a = l2a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s1i = 0i32;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m18, &[Value::R(s0a.clone()), Value::I(s1i)]))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
21 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = None;
s2a = l2a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = 0i32;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m18, &[Value::R(s0a.clone()), Value::I(s1i)]))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
25 => {
s0i = 0i32;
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
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 117; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m16, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = None;
s2a = l3a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s1i = 0i32;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m18, &[Value::R(s0a.clone()), Value::I(s1i)]))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
44 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
46 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1686::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = None;
s2a = l3a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 112; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l1a.clone();
s1a = l3a.clone();
s2a = match rt.get_static("com/google/common/util/concurrent/DirectExecutor", "INSTANCE", "Lcom/google/common/util/concurrent/DirectExecutor;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 110; continue 'run;
}
78 => {
l4a = s0a.take();
s0a = match rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l4a.clone();
match rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l5a = s0a.take();
pc = 101; continue 'run;
}
94 => {
l6a = s0a.take();
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Failure", "FALLBACK_INSTANCE", "Lcom/google/common/util/concurrent/AbstractFuture$Failure;")?.r();
l5a = s0a.take();
pc = 101; continue 'run;
}
101 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l5a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
l6i = s0i;
pc = 110; continue 'run;
}
110 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
112 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 117; continue 'run;
}
117 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Cancellation"));
if s0i == 0 { pc = 138; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1i = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "wasInterrupted", "Z", &s1a)?.i();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 138; continue 'run;
}
138 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 78; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 94; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 94; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Trusted"));
if s0i == 0 { pc = 65; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Cancellation"));
if s0i == 0 { pc = 60; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "wasInterrupted", "Z", &s0a)?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "cause", "Ljava/lang/Throwable;", &s0a)?.r();
if s0a.is_none() { pc = 56; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l2a.clone();
s3a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Cancellation", "cause", "Ljava/lang/Throwable;", &s3a)?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1685::m0"), &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
56 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_CANCELLED", "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;")?.r();
pc = 59; continue 'run;
}
59 => {
l1a = s0a.take();
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
65 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/internal/InternalFutureFailureAccess"));
if s0i == 0 { pc = 93; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/internal/InternalFutureFailureAccess")?;
s0a = rt.init("com/google/common/util/concurrent/internal/InternalFutures").and_then(|()| rt.enter(calcite_modkit::linked!("m2_library_failureaccess::c1::m0"), &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 93; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
93 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "isCancelled", "()Z", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "GENERATE_CANCELLATION_CAUSES", "Z")?.i();
if s0i != 0 { pc = 110; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0i = 1i32;
pc = 111; continue 'run;
}
110 => {
s0i = 0i32;
pc = 111; continue 'run;
}
111 => {
s1i = l1i;
s0i = s0i & s1i;
if s0i == 0 { pc = 123; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Cancellation", "CAUSELESS_CANCELLED", "Lcom/google/common/util/concurrent/AbstractFuture$Cancellation;")?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
123 => {
s0a = l0a.clone();
s0a = match rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m17, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 167; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = match rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2i = 0i32;
s3a = match rt.new_object("java/lang/IllegalArgumentException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s4a = s3a.clone(); 
s5a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s6a = s5a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s6a = Some(rt.intern("get() did not throw CancellationException, despite reporting isCancelled() == true: "));
s5a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s6a = l0a.clone();
s5a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s5a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1685::m0"), &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
167 => {
s0a = l2a.clone();
s0a = match rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m30, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
172 => {
l2a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 213; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.new_object("java/lang/IllegalArgumentException")?;
s4a = s3a.clone(); 
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("get() did not throw CancellationException, despite reporting isCancelled() == true: "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6a = l0a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6a = l2a.clone();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1685::m0"), &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
213 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/util/concurrent/ExecutionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s2a.clone())])?.r();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
225 => {
l2a = s0a.take();
s0i = l1i;
if s0i != 0 { pc = 265; continue 'run; }
pc = 230; continue 'run;
}
230 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/IllegalArgumentException")?;
s3a = s2a.clone(); 
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("get() threw CancellationException, despite reporting isCancelled() == false: "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l2a.clone();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
265 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Cancellation")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l2a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1685::m0"), &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
275 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/common/util/concurrent/AbstractFuture$Failure")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1688::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 172; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/CancellationException") { s0a = Some(thrown.0); pc = 225; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 275; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 275; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 172; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/CancellationException") { s0a = Some(thrown.0); pc = 225; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 275; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 275; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/concurrent/Future", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 16; continue 'run; }
pc = 13; continue 'run;
}
13 => {
rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m2, &[]))?;
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
18 => {
l2a = s0a.take();
s0i = 1i32;
l1i = s0i;
pc = 2; continue 'run;
}
24 => {
l3a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 32; continue 'run; }
pc = 29; continue 'run;
}
29 => {
rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m2, &[]))?;
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InterruptedException") { s0a = Some(thrown.0); pc = 18; continue 'run; } s0a = Some(thrown.0); pc = 24; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
pc = 4; continue 'run;
}
4 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "releaseWaiters", "()V", &[Value::R(s0a.clone())])?;
s0i = l1i;
if s0i == 0 { pc = 18; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "interruptTask", "()V", &[Value::R(s0a.clone())])?;
s0i = 0i32;
l1i = s0i;
pc = 18; continue 'run;
}
18 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "afterDone", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = None;
l2a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 131; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l3a.clone();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Listener", "next", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &s0a)?.r();
l3a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Listener", "task", "Ljava/lang/Runnable;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
if s0i == 0 { pc = 112; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "owner", "Lcom/google/common/util/concurrent/AbstractFuture;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l6a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 109; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l6a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m16, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s2a = l7a.clone();
s0i = rt.init("com/google/common/util/concurrent/AbstractFutureState").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1702::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 109; continue 'run; }
pc = 106; continue 'run;
}
106 => {
pc = 4; continue 'run;
}
109 => {
pc = 128; continue 'run;
}
112 => {
s0a = l5a.clone();
s1a = l4a.clone();
s1a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Listener", "executor", "Ljava/util/concurrent/Executor;", &s1a)?.r();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/concurrent/Executor")?;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m29, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 128; continue 'run;
}
128 => {
pc = 30; continue 'run;
}
131 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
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

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Trusted"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$Failure"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/util/concurrent/AbstractFuture$Failure")?;
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Failure", "exception", "Ljava/lang/Throwable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 1i32;
pc = 9; continue 'run;
}
8 => {
s0i = 0i32;
pc = 9; continue 'run;
}
9 => {
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "isCancelled", "()Z", &[Value::R(s1a.clone())])?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 28; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "wasInterrupted", "()Z", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "java/util/concurrent/Future", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 28; continue 'run;
}
28 => {
return Ok(Value::Void);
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/util/concurrent/AbstractFuture$Listener", "TOMBSTONE", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "gasListeners", "(Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
l3a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$Listener", "next", "Lcom/google/common/util/concurrent/AbstractFuture$Listener;", &s0a)?.r();
l2a = s0a.take();
s0a = l4a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/util/concurrent/AbstractFuture$Listener", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
l3a = s0a.take();
pc = 10; continue 'run;
}
34 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("com.google.common.util.concurrent."));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 51; continue 'run;
}
39 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s1i = 64i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "toHexString", "(I)Ljava/lang/String;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("[status="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "isCancelled", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 92; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l1a.clone();
s1a = Some(rt.intern("CANCELLED"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 112; continue 'run;
}
92 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 107; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 112; continue 'run;
}
107 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 112; continue 'run;
}
112 => {
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/concurrent/ScheduledFuture"));
if s0i == 0 { pc = 45; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("remaining delay=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/concurrent/ScheduledFuture")?;
s2a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s1j = rt.invoke(Call::Interface, "java/util/concurrent/ScheduledFuture", "getDelay", "(Ljava/util/concurrent/TimeUnit;)J", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.j();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = Some(rt.intern(" ms]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s1a = Some(rt.intern("PENDING"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "value", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture"));
if s0i == 0 { pc = 56; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", setFuture=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s2a = rt.check_cast(s2a.take(), "com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture")?;
s2a = rt.get_field("com/google/common/util/concurrent/AbstractFuture$DelegatingToFuture", "future", "Lcom/google/common/util/concurrent/ListenableFuture;", &s2a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m28, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 125; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "pendingToString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/google/common/base/Strings").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c149::m2"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 101; continue 'run;
}
68 => {
l5a = s0a.take();
s0a = l5a.clone();
rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m3, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Exception thrown from implementation: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 101; continue 'run;
}
101 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 125; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", info=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 125; continue 'run;
}
125 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractFuture", "isDone", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 147; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = l1a.clone();
s1i = l2i;
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "delete", "(II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 147; continue 'run;
}
147 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m17, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("SUCCESS, result=["));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
match rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m27, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 89; continue 'run;
}
30 => {
l2a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("FAILURE, cause=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/ExecutionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 89; continue 'run;
}
55 => {
l2a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("CANCELLED"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 89; continue 'run;
}
67 => {
l2a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("UNKNOWN, cause=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" thrown from get()]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 89; continue 'run;
}
89 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 30; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/CancellationException") { s0a = Some(thrown.0); pc = 55; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 67; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 15; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s1a = Some(rt.intern("null"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 59; continue 'run;
}
15 => {
s0a = l2a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 31; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1a = Some(rt.intern("this future"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 59; continue 'run;
}
31 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "toHexString", "(I)Ljava/lang/String;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 16; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l1a.clone();
s1a = Some(rt.intern("this future"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 22; continue 'run;
}
16 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 22; continue 'run;
}
22 => {
pc = 45; continue 'run;
}
25 => {
l3a = s0a.take();
s0a = l3a.clone();
rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m3, &[Value::R(s0a.clone())]))?;
s0a = l1a.clone();
s1a = Some(rt.intern("Exception thrown from implementation: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 45; continue 'run;
}
45 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 25; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s1a = l0a.clone();
match rt.invoke(Call::Interface, "java/util/concurrent/Executor", "execute", "(Ljava/lang/Runnable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 54; continue 'run;
}
10 => {
l2a = s0a.take();
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "log", "Lcom/google/common/util/concurrent/LazyLogger;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/LazyLogger", "get", "()Ljava/util/logging/Logger;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("java/util/logging/Level", "SEVERE", "Ljava/util/logging/Level;")?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("RuntimeException while executing runnable "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" with executor "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.invoke(Call::Virtual, "java/util/logging/Logger", "log", "(Ljava/util/logging/Level;Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 54; continue 'run;
}
54 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 10; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("com/google/common/util/concurrent/AbstractFutureState", "NULL", "Ljava/lang/Object;")?.r();
pc = 11; continue 'run;
}
10 => {
s0a = l0a.clone();
pc = 11; continue 'run;
}
11 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m16, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.init("com/google/common/util/concurrent/AbstractFuture").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m18, &[Value::R(s0a.clone()), Value::I(s1i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractFuture",
    super_name: "com/google/common/util/concurrent/AbstractFutureState",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(JLjava/util/concurrent/TimeUnit;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getFromAlreadyDoneTrustedFuture", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDoneValue", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getKnownSuccessfulDoneValue", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "notInstanceOfDelegatingToFuture", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isDone", descriptor: "()Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isCancelled", descriptor: "()Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cancel", descriptor: "(Z)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "interruptTask", descriptor: "()V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wasInterrupted", descriptor: "()Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addListener", descriptor: "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(TV;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "setException", descriptor: "(Ljava/lang/Throwable;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFuture", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;)Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<+TV;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getFutureValue", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;)Ljava/lang/Object;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "getUninterruptibly", descriptor: "(Ljava/util/concurrent/Future;)Ljava/lang/Object;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/concurrent/Future<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture;Z)V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/common/util/concurrent/AbstractFuture<*>;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "afterDone", descriptor: "()V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryInternalFastPathGetFailure", descriptor: "()Ljava/lang/Throwable;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maybePropagateCancellationTo", descriptor: "(Ljava/util/concurrent/Future;)V", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("(Ljava/util/concurrent/Future<*>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "clearListeners", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture$Listener;)Lcom/google/common/util/concurrent/AbstractFuture$Listener;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pendingToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addPendingString", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addDoneString", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendResultObject", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/Object;)V", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendUserObject", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/Object;)V", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "executeListener", descriptor: "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maskNull", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;)Ljava/lang/Object;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/util/concurrent/AbstractFuture;Z)V", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;", "Lcom/google/j2objc/annotations/ReflectionSupport;"],
    meta: Meta { access: 0x421, signature: Some("<V:Ljava/lang/Object;>Lcom/google/common/util/concurrent/AbstractFutureState<TV;>;"), annotations: &[] },
    record: &[],
};
