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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0i = rt.get_static("net/minecraft/resources/Identifier", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m32, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
25 => {
s0i = rt.get_static("net/minecraft/resources/Identifier", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 46; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l2a.clone();
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m31, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 46; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
46 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("net/minecraft/resources/Identifier", "namespace", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("net/minecraft/resources/Identifier", "path", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/resources/Identifier")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m33, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s3a = l0a.clone();
s4a = l1a.clone();
s3a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m36, &[Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
rt.enter(crate::m11_library_server::c360::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 58i32;
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m7, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/resources/Identifier")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("minecraft"));
s3a = Some(rt.intern("minecraft"));
s4a = l0a.clone();
s3a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m36, &[Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
rt.enter(crate::m11_library_server::c360::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
if s0i < 0 { pc = 42; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0i = l2i;
if s0i == 0 { pc = 37; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l3a.clone();
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = l3a.clone();
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
42 => {
s0a = l0a.clone();
s0a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = match rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m3, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m1"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c360::m38, descriptor: "(Ljava/lang/String;Lnet/minecraft/IdentifierException;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c64::m3"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "net/minecraft/IdentifierException") { s0a = Some(thrown.0); pc = 8; continue 'run; } return Err(thrown); }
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
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/resources/Identifier")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m36, &[Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
rt.enter(crate::m11_library_server::c360::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "withPath", "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.concat("\u{1}\u{1}", &[], &[(b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "withPath", "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.concat("\u{1}\u{1}", &[], &[(b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "withPath", "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.concat("\u{1}:\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/resources/Identifier"));
if s0i == 0 { pc = 53; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/resources/Identifier")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 1i32;
pc = 52; continue 'run;
}
51 => {
s0i = 0i32;
pc = 52; continue 'run;
}
52 => {
return Ok(Value::I(s0i));
}
53 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 31i32;
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s0a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "compareTo", "(Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 28; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "compareTo", "(Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
pc = 28; continue 'run;
}
28 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "getNamespace", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = l0a.clone();
s5a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "getPath", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s0a = rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/nio/file/Path", "normalize", "()Ljava/nio/file/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/nio/file/Path", "normalize", "()Ljava/nio/file/Path;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/nio/file/Path", "startsWith", "(Ljava/nio/file/Path;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 81; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s3a = Some(rt.intern("Identifier \"%s\" tried to access path \"%s\" from root \"%s\""));
s4i = 3i32;
s4a = rt.new_ref_array("java/lang/Object", s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7a = l0a.clone();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 1i32;
s7a = l3a.clone();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 2i32;
s7a = l4a.clone();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s2a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
81 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1i = 47i32;
s2i = 95i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(CC)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s1i = 58i32;
s2i = 95i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(CC)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.concat("\u{1}.\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = Some(rt.intern("minecraft"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s0a)?.r();
pc = 23; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "toLanguageKey", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 23; continue 'run;
}
23 => {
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "namespace", "Ljava/lang/String;", &s0a)?.r();
s1a = Some(rt.intern("minecraft"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/resources/Identifier", "path", "Ljava/lang/String;", &s0a)?.r();
pc = 23; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 23; continue 'run;
}
23 => {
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
s1a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "toLanguageKey", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1}.\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "toLanguageKey", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.concat("\u{1}.\u{1}.\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 29; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m34, &[Value::I(s0i)]))?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
23 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
29 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern(".."));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
11 => {
s0i = 0i32;
l1i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 40; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m35, &[Value::I(s0i)]))?.i();
if s0i != 0 { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
34 => {
l1i = l1i.wrapping_add(1i32);
pc = 13; continue 'run;
}
40 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l0a.clone();
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m32, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("net/minecraft/IdentifierException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.concat("Non [a-z0-9_.-] character in namespace of identifier: \u{1}:\u{1}", &[], &[(b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone()))])?;
rt.invoke(Call::Special, "net/minecraft/IdentifierException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 95i32;
if s0i == s1i { pc = 48; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l0i;
s1i = 45i32;
if s0i == s1i { pc = 48; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l0i;
s1i = 97i32;
if s0i < s1i { pc = 24; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = l0i;
s1i = 122i32;
if s0i <= s1i { pc = 48; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l0i;
s1i = 48i32;
if s0i < s1i { pc = 36; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = l0i;
s1i = 57i32;
if s0i <= s1i { pc = 48; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = l0i;
s1i = 47i32;
if s0i == s1i { pc = 48; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = l0i;
s1i = 46i32;
if s0i != s1i { pc = 52; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = 1i32;
pc = 53; continue 'run;
}
52 => {
s0i = 0i32;
pc = 53; continue 'run;
}
53 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 95i32;
if s0i == s1i { pc = 42; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l0i;
s1i = 45i32;
if s0i == s1i { pc = 42; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l0i;
s1i = 97i32;
if s0i < s1i { pc = 24; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = l0i;
s1i = 122i32;
if s0i <= s1i { pc = 42; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l0i;
s1i = 48i32;
if s0i < s1i { pc = 36; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = l0i;
s1i = 57i32;
if s0i <= s1i { pc = 42; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = l0i;
s1i = 46i32;
if s0i != s1i { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = 1i32;
pc = 47; continue 'run;
}
46 => {
s0i = 0i32;
pc = 47; continue 'run;
}
47 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0i = rt.init("net/minecraft/resources/Identifier").and_then(|()| rt.enter(crate::m11_library_server::c360::m31, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("net/minecraft/IdentifierException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.concat("Non [a-z0-9/._-] character in path of location: \u{1}:\u{1}", &[], &[(b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone()))])?;
rt.invoke(Call::Special, "net/minecraft/IdentifierException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
s0a = l1a.clone();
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
s1a = rt.check_cast(s1a.take(), "net/minecraft/resources/Identifier")?;
s0i = rt.invoke(Call::Virtual, "net/minecraft/resources/Identifier", "compareTo", "(Lnet/minecraft/resources/Identifier;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/IdentifierException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Not a valid resource location: \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("net/minecraft/resources/Identifier"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("net/minecraft/resources/Identifier", "$assertionsDisabled", Value::I(s0i))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c360::m9, descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/resources/Identifier", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "comapFlatMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "stable", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/resources/Identifier", "CODEC", Value::R(s0a.clone()))?;
s0a = rt.get_static("net/minecraft/network/codec/ByteBufCodecs", "STRING_UTF8", "Lnet/minecraft/network/codec/StreamCodec;")?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c360::m3, descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true }, vec![]);
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "net/minecraft/resources/Identifier", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "net/minecraft/network/codec/StreamCodec", "map", "(Ljava/util/function/Function;Ljava/util/function/Function;)Lnet/minecraft/network/codec/StreamCodec;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("net/minecraft/resources/Identifier", "STREAM_CODEC", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("argument.id.invalid"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(calcite_modkit::linked!("m4_library_brigadier::c9::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/resources/Identifier", "ERROR_INVALID", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/resources/Identifier",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Comparable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createUntrusted", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromNamespaceAndPath", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withDefaultNamespace", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryParse", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryBuild", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "bySeparator", descriptor: "(Ljava/lang/String;C)Lnet/minecraft/resources/Identifier;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryBySeparator", descriptor: "(Ljava/lang/String;C)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/DataResult<Lnet/minecraft/resources/Identifier;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getPath", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNamespace", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withPath", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withPath", descriptor: "(Ljava/util/function/UnaryOperator;)Lnet/minecraft/resources/Identifier;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lnet/minecraft/resources/Identifier;"), annotations: &[] }, default: None },
        MethodInfo { name: "withPrefix", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withSuffix", descriptor: "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Lnet/minecraft/resources/Identifier;)I", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveAgainst", descriptor: "(Ljava/nio/file/Path;)Ljava/nio/file/Path;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toDebugFileName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toLanguageKey", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toShortLanguageKey", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toShortString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toLanguageKey", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toLanguageKey", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readGreedy", descriptor: "(Lcom/mojang/brigadier/StringReader;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/mojang/brigadier/StringReader;)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readNonEmpty", descriptor: "(Lcom/mojang/brigadier/StringReader;)Lnet/minecraft/resources/Identifier;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllowedInIdentifier", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isValidPath", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isValidNamespace", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assertValidNamespace", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "validPathChar", descriptor: "(C)Z", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "validNamespaceChar", descriptor: "(C)Z", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "assertValidPath", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$read$0", descriptor: "(Ljava/lang/String;Lnet/minecraft/IdentifierException;)Ljava/lang/String;", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CODEC", descriptor: "Lcom/mojang/serialization/Codec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/Codec<Lnet/minecraft/resources/Identifier;>;"), annotations: &[] } }, FieldInfo { name: "STREAM_CODEC", descriptor: "Lnet/minecraft/network/codec/StreamCodec;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/network/codec/StreamCodec<Lio/netty/buffer/ByteBuf;Lnet/minecraft/resources/Identifier;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INVALID", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NAMESPACE_SEPARATOR", descriptor: "C", is_static: true, constant: Some(Constant::Int(58)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_NAMESPACE", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("minecraft")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "REALMS_NAMESPACE", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("realms")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ALLOWED_NAMESPACE_CHARACTERS", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("[a-z0-9_.-]")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "namespace", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "path", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("Ljava/lang/Object;Ljava/lang/Comparable<Lnet/minecraft/resources/Identifier;>;"), annotations: &[] },
    record: &[],
};
