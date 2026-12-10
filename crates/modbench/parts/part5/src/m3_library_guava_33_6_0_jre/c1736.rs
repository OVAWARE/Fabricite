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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/util/concurrent/AbstractTransformFuture$AsyncTransformFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1734::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s2a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1893::m26, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l3a.clone();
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
let mut s0a: Ref = None;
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
s0a = rt.new_object("com/google/common/util/concurrent/AbstractTransformFuture$TransformFuture")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1735::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s2a = rt.init("com/google/common/util/concurrent/MoreExecutors").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1893::m26, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "addListener", "(Ljava/lang/Runnable;Ljava/util/concurrent/Executor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l3a.clone();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1834::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/util/concurrent/ListenableFuture")?;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", &s0a, Value::R(s1a.clone()))?;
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
s0a = rt.get_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", "Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "isCancelled", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
if s1a.is_some() { pc = 22; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s1i = 1i32;
pc = 23; continue 'run;
}
22 => {
s1i = 0i32;
pc = 23; continue 'run;
}
23 => {
s0i = s0i | s1i;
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
if s0i == 0 { pc = 38; continue 'run; }
pc = 37; continue 'run;
}
37 => {
return Ok(Value::Void);
}
38 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/util/concurrent/ListenableFuture", "isCancelled", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setFuture", "(Lcom/google/common/util/concurrent/ListenableFuture;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l3i = s0i;
return Ok(Value::Void);
}
59 => {
s0a = l1a.clone();
s0a = match rt.init("com/google/common/util/concurrent/Futures").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1854::m29, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 109; continue 'run;
}
67 => {
l4a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "cancel", "(Z)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::Void);
}
76 => {
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/ExecutionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
89 => {
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
99 => {
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
109 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "doTransform", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", &s0a, Value::R(s1a.clone()))?;
pc = 155; continue 'run;
}
125 => {
l5a = s0a.take();
s0a = l5a.clone();
match rt.init("com/google/common/util/concurrent/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1899::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l0a.clone();
s1a = l5a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setException", "(Ljava/lang/Throwable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
145 => {
l6a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", &s0a, Value::R(s1a.clone()))?;
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
155 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "setResult", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/CancellationException") { s0a = Some(thrown.0); pc = 67; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/ExecutionException") { s0a = Some(thrown.0); pc = 76; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 89; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Error") { s0a = Some(thrown.0); pc = 99; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 125; continue 'run; } s0a = Some(thrown.0); pc = 145; continue 'run; }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 145; continue 'run; }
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
s0a = rt.get_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/util/concurrent/AbstractTransformFuture", "maybePropagateCancellationTo", "(Ljava/util/concurrent/Future;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractTransformFuture", "inputFuture", "Lcom/google/common/util/concurrent/ListenableFuture;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/AbstractTransformFuture", "function", "Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c1692::m24, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = Some(rt.intern(""));
l4a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 49; continue 'run; }
pc = 23; continue 'run;
}
23 => {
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
l4a = s0a.take();
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 83; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("function=["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
83 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 107; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
107 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/AbstractTransformFuture",
    super_name: "com/google/common/util/concurrent/FluentFuture$TrustedFuture",
    interfaces: &["java/lang/Runnable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "createAsync", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/util/concurrent/AsyncFunction;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TI;>;Lcom/google/common/util/concurrent/AsyncFunction<-TI;+TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Lcom/google/common/base/Function;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Lcom/google/common/util/concurrent/ListenableFuture<TI;>;Lcom/google/common/base/Function<-TI;+TO;>;Ljava/util/concurrent/Executor;)Lcom/google/common/util/concurrent/ListenableFuture<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/util/concurrent/ListenableFuture;Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/util/concurrent/ListenableFuture<+TI;>;TF;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doTransform", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TF;TI;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "setResult", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "afterDone", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pendingToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "inputFuture", descriptor: "Lcom/google/common/util/concurrent/ListenableFuture;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/common/util/concurrent/ListenableFuture<+TI;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "function", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("TF;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x420, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;F:Ljava/lang/Object;T:Ljava/lang/Object;>Lcom/google/common/util/concurrent/FluentFuture$TrustedFuture<TO;>;Ljava/lang/Runnable;"), annotations: &[] },
    record: &[],
};
