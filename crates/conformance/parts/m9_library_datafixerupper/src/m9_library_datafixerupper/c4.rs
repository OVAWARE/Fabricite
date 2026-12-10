#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/DataResult$Instance", "$VALUES", "[Lcom/mojang/serialization/DataResult$Instance;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/mojang/serialization/DataResult$Instance;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/mojang/serialization/DataResult$Instance;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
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
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m1, &[Value::R(s0a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/DataResult$Instance", name: "lambda$lift1$0", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;" }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
s1a = l1a.clone();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "ap", "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 130; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 130; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 130; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Success")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/util/function/BiFunction")?;
s3a = l5a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s4a = l6a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s2a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = l4a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone())])?.r();
s4a = l5a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l6a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
130 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.enter(crate::m9_library_datafixerupper::c446::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l4a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 170; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 170; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 170; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 170; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Success")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/mojang/datafixers/util/Function3")?;
s3a = l6a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s4a = l7a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s5a = l8a.clone();
s5a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s5a.clone())])?.r();
s2a = rt.invoke(Call::Interface, "com/mojang/datafixers/util/Function3", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s3a = l5a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone())])?.r();
s4a = l6a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l7a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l8a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "lifecycle", "()Lcom/mojang/serialization/Lifecycle;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "com/mojang/serialization/Lifecycle", "add", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m9_library_datafixerupper::c51::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
170 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s0a = rt.enter(crate::m9_library_datafixerupper::c446::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Instance", "ap", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
s0a = rt.new_ref_array("com/mojang/serialization/DataResult$Instance", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/mojang/serialization/DataResult$Instance", "INSTANCE", "Lcom/mojang/serialization/DataResult$Instance;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/DataResult$Instance")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("INSTANCE"));
s3i = 0i32;
rt.enter(crate::m9_library_datafixerupper::c4::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/mojang/serialization/DataResult$Instance", "INSTANCE", Value::R(s0a.clone()))?;
s0a = rt.init("com/mojang/serialization/DataResult$Instance").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c4::m10, &[]))?.r();
rt.put_static("com/mojang/serialization/DataResult$Instance", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/DataResult$Instance",
    super_name: "java/lang/Enum",
    interfaces: &["com/mojang/datafixers/kinds/Applicative"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/mojang/serialization/DataResult$Instance;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult$Instance;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TR;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TT;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "point", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lift1", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Ljava/util/function/Function;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;Ljava/util/function/Function<TA;TR;>;>;)Ljava/util/function/Function<Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TA;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;Ljava/util/function/Function<TA;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TA;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap2", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;Ljava/util/function/BiFunction<TA;TB;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TA;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TB;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap3", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;Lcom/mojang/datafixers/util/Function3<TT1;TT2;TT3;TR;>;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TT1;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TT2;>;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TT3;>;)Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/DataResult$Mu;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lift1$0", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lcom/mojang/serialization/DataResult$Instance;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INSTANCE", descriptor: "Lcom/mojang/serialization/DataResult$Instance;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/mojang/serialization/DataResult$Instance;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lcom/mojang/serialization/DataResult$Instance;>;Lcom/mojang/datafixers/kinds/Applicative<Lcom/mojang/serialization/DataResult$Mu;Lcom/mojang/serialization/DataResult$Instance$Mu;>;"), annotations: &[] },
    record: &[],
};
