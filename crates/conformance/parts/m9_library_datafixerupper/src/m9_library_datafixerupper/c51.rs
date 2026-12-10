#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Record", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/DataResult$Success", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/DataResult$Success", "lifecycle", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s3a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s3a)?.r();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Success", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s3a)?.r();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s1a)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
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
s1a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/DataResult$Success", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "addLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Success"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Success")?;
l3a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Success")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s2a)?.r();
s2a = rt.check_cast(s2a.take(), "java/util/function/Function")?;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s3a)?.r();
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/DataResult$Error"));
if s0i == 0 { pc = 92; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Error")?;
l4a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/DataResult$Error")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Error", "messageSupplier", "Ljava/util/function/Supplier;", &s2a)?.r();
s3a = l4a.clone();
s3a = rt.get_field("com/mojang/serialization/DataResult$Error", "partialValue", "Ljava/util/Optional;", &s3a)?.r();
s4a = l0a.clone();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Success", name: "lambda$ap$0", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;" }, vec![Value::R(s4a.clone())]);
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
rt.enter(crate::m9_library_datafixerupper::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
92 => {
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

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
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
s0a = rt.new_object("com/mojang/serialization/DataResult$Success")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s2a)?.r();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("DataResult.Success[\u{1}]", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["value", "lifecycle"], &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["value", "lifecycle"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("com/mojang/serialization/DataResult$Success", "lifecycle", "Lcom/mojang/serialization/Lifecycle;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("com/mojang/serialization/DataResult$Success", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/DataResult$Success",
    super_name: "java/lang/Record",
    interfaces: &["com/mojang/serialization/DataResult"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TR;Lcom/mojang/serialization/Lifecycle;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "result", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "error", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Lcom/mojang/serialization/DataResult$Error<TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasResultOrPartial", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resultOrPartial", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/Optional;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "resultOrPartial", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOrThrow", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Throwable;>(Ljava/util/function/Function<Ljava/lang/String;TE;>;)TR;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "getPartialOrThrow", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Throwable;>(Ljava/util/function/Function<Ljava/lang/String;TE;>;)TR;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+TT;>;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapOrElse", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+TT;>;Ljava/util/function/Function<-Lcom/mojang/serialization/DataResult$Error<TR;>;+TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifSuccess", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TR;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifError", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Lcom/mojang/serialization/DataResult$Error<TR;>;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "promotePartial", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R2:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+Lcom/mojang/serialization/DataResult<TR2;>;>;)Lcom/mojang/serialization/DataResult<TR2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R2:Ljava/lang/Object;>(Lcom/mojang/serialization/DataResult<Ljava/util/function/Function<TR;TR2;>;>;)Lcom/mojang/serialization/DataResult<TR2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Supplier<TR;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setPartial", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TR;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isSuccess", descriptor: "()Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TR;"), annotations: &[] }, default: None },
        MethodInfo { name: "lifecycle", descriptor: "()Lcom/mojang/serialization/Lifecycle;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ap$0", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TR;"), annotations: &[] } }, FieldInfo { name: "lifecycle", descriptor: "Lcom/mojang/serialization/Lifecycle;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<R:Ljava/lang/Object;>Ljava/lang/Record;Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] },
    record: &[("value", "Ljava/lang/Object;", Some("TR;")), ("lifecycle", "Lcom/mojang/serialization/Lifecycle;", None)],
};
