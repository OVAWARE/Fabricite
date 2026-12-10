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
rt.invoke(Call::Special, "java/lang/Record", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/DataResult$Error", "messageSupplier", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/DataResult$Error", "partialValue", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/DataResult$Error", "lifecycle", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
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
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "message", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Throwable")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "message", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Throwable")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s4a)?.r();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Error", name: "lambda$promotePartial$0", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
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
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Success"));
if s0i == 0 { pc = 77; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Success")?;
l4a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l4a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s3a)?.r();
s3a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s3a.clone())])?.r();
s4a = l3a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
77 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Error"));
if s0i == 0 { pc = 112; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Error")?;
l5a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Error", name: "lambda$flatMap$1", descriptor: "(Lcom/mojang/serialization/DataResult$Error;)Ljava/lang/String;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s3a = l5a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l3a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
112 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Success"));
if s0i == 0 { pc = 53; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Success")?;
l3a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l3a.clone();
s4a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s4a)?.r();
s4a = rt.check_cast(s4a.take(), "java/util/function/Function")?;
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Error"));
if s0i == 0 { pc = 97; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Error")?;
l4a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l4a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Error", name: "lambda$ap$2", descriptor: "(Lcom/mojang/serialization/DataResult$Error;)Ljava/lang/String;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l4a.clone();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c78::m36, descriptor: "(Lcom/mojang/serialization/DataResult$Error;Ljava/lang/Object;)Ljava/util/Optional;", is_static: true }, vec![Value::R(s4a.clone())]);
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
97 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "setPartial", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s4a)?.r();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Error", name: "lambda$mapError$5", descriptor: "(Ljava/util/function/UnaryOperator;)Ljava/lang/String;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s4a)?.r();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "message", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s1a)?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c78::m34, descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(""));
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.concat("DataResult.Error['\u{1}'\u{1}]", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["messageSupplier", "partialValue", "lifecycle"], &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["messageSupplier", "partialValue", "lifecycle"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "setLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "mapError", "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "setPartial", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "setPartial", "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "ap", "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult$Error;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat(": \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Interface, "java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c78::m37, descriptor: "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l1a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/DataResult$Success")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s3a)?.r();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/DataResult$Error",
    super_name: "java/lang/Record",
    interfaces: &["com/mojang/serialization/DataResult"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/function/Supplier;Ljava/util/Optional;Lcom/mojang/serialization/Lifecycle;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<Ljava/lang/String;>;Ljava/util/Optional<TR;>;Lcom/mojang/serialization/Lifecycle;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "message", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "result", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "error", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Lcom/mojang/serialization/DataResult$Error<TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasResultOrPartial", descriptor: "()Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resultOrPartial", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/Optional;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "resultOrPartial", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOrThrow", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Throwable;>(Ljava/util/function/Function<Ljava/lang/String;TE;>;)TR;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "getPartialOrThrow", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Throwable;>(Ljava/util/function/Function<Ljava/lang/String;TE;>;)TR;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+TT;>;)Lcom/mojang/serialization/DataResult$Error<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapOrElse", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+TT;>;Ljava/util/function/Function<-Lcom/mojang/serialization/DataResult$Error<TR;>;+TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifSuccess", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TR;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifError", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Lcom/mojang/serialization/DataResult$Error<TR;>;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "promotePartial", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R2:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+Lcom/mojang/serialization/DataResult<TR2;>;>;)Lcom/mojang/serialization/DataResult$Error<TR2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R2:Ljava/lang/Object;>(Lcom/mojang/serialization/DataResult<Ljava/util/function/Function<TR;TR2;>;>;)Lcom/mojang/serialization/DataResult$Error<TR2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<TR;>;)Lcom/mojang/serialization/DataResult$Error<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TR;)Lcom/mojang/serialization/DataResult$Error<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/DataResult$Error<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult$Error;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult$Error<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isSuccess", descriptor: "()Z", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "messageSupplier", descriptor: "()Ljava/util/function/Supplier;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/function/Supplier<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "partialValue", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lifecycle", descriptor: "()Lcom/mojang/serialization/Lifecycle;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ap", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toString$6", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mapError$5", descriptor: "(Ljava/util/function/UnaryOperator;)Ljava/lang/String;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap$4", descriptor: "(Lcom/mojang/serialization/DataResult$Error;Ljava/lang/Object;)Ljava/util/Optional;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap$3", descriptor: "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap$2", descriptor: "(Lcom/mojang/serialization/DataResult$Error;)Ljava/lang/String;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$flatMap$1", descriptor: "(Lcom/mojang/serialization/DataResult$Error;)Ljava/lang/String;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$promotePartial$0", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "messageSupplier", descriptor: "Ljava/util/function/Supplier;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/function/Supplier<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "partialValue", descriptor: "Ljava/util/Optional;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Optional<TR;>;"), annotations: &[] } }, FieldInfo { name: "lifecycle", descriptor: "Lcom/mojang/serialization/Lifecycle;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<R:Ljava/lang/Object;>Ljava/lang/Record;Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] },
    record: &[("messageSupplier", "Ljava/util/function/Supplier;", Some("Ljava/util/function/Supplier<Ljava/lang/String;>;")), ("partialValue", "Ljava/util/Optional;", Some("Ljava/util/Optional<TR;>;")), ("lifecycle", "Lcom/mojang/serialization/Lifecycle;", None)],
};
