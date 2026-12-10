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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s3a = l2a.clone();
s3a = rt.init("com/typesafe/config/impl/ResolveStatus").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c134::m3, &[Value::R(s3a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c50::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigList", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
s2a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if !Rt::strings_equal(&s1a, &s2a) { pc = 22; continue 'run; }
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
rt.put_field("com/typesafe/config/impl/SimpleConfigList", "resolved", &s0a, Value::I(s1i))?;
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.init("com/typesafe/config/impl/ResolveStatus").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c134::m3, &[Value::R(s1a.clone())]))?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 61; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("SimpleConfigList created with wrong resolve status: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
61 => {
return Ok(Value::Void);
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
s0a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 18; continue 'run;
}
18 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 18; continue 'run;
}
51 => {
s0a = l1a.clone();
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
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "resolved", "Z", &s0a)?.i();
s0a = rt.init("com/typesafe/config/impl/ResolveStatus").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c134::m4, &[Value::I(s0i)]))?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = match rt.enter(crate::m0_com_typesafe_config::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
7 => {
l3a = s0a.take();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
10 => {
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("unexpected checked exception"));
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/RuntimeException") { s0a = Some(thrown.0); pc = 7; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 10; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 126; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l6a = s0a.take();
s0a = l1a.clone();
s1a = None;
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/AbstractConfigValue$Modifier", "modifyChildMayThrow", "(Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 102; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l7a.clone();
s1a = l6a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 102; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0i = 0i32;
l8i = s0i;
pc = 71; continue 'run;
}
71 => {
s0i = l8i;
s1i = l4i;
if s0i >= s1i { pc = 102; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s1a)?.r();
s2i = l8i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l8i = l8i.wrapping_add(1i32);
pc = 71; continue 'run;
}
102 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 120; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l7a.clone();
if s0a.is_none() { pc = 120; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l3a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 120; continue 'run;
}
120 => {
l4i = l4i.wrapping_add(1i32);
pc = 16; continue 'run;
}
126 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 161; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 148; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
s4a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
148 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
161 => {
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "resolved", "Z", &s0a)?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "isRestrictedToChild", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = match rt.new_object("com/typesafe/config/impl/SimpleConfigList$ResolveModifier") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l0a.clone();
s3a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource", "pushParent", "(Lcom/typesafe/config/impl/Container;)Lcom/typesafe/config/impl/ResolveSource;", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.enter(crate::m0_com_typesafe_config::c147::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l1a.clone();
s2a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "options", "()Lcom/typesafe/config/ConfigResolveOptions;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigResolveOptions", "getAllowUnresolved", "()Z", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s2i == 0 { pc = 56; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s2a = None;
pc = 59; continue 'run;
}
56 => {
s2a = match rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 59; continue 'run;
}
59 => {
s0a = match rt.enter(crate::m0_com_typesafe_config::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/SimpleConfigList$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l4a.clone();
s0a = match rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
74 => {
l3a = s0a.take();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
l3a = s0a.take();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
80 => {
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("unexpected checked exception"));
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/impl/AbstractConfigValue$NotPossibleToResolve") { s0a = Some(thrown.0); pc = 74; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/RuntimeException") { s0a = Some(thrown.0); pc = 77; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 80; continue 'run; } return Err(thrown); }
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/typesafe/config/impl/SimpleConfigList$1")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c144::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s2a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c148::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 54; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "canEqual", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s1a)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 48; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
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
54 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s1a = Some(rt.intern("[]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 350; continue 'run;
}
22 => {
s0a = l1a.clone();
s1a = Some(rt.intern("["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l1a.clone();
s1i = 10i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 44; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 55; continue 'run;
}
55 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 301; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l6a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getOriginComments", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 177; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
pc = 112; continue 'run;
}
112 => {
s0i = l10i;
s1i = l9i;
if s0i >= s1i { pc = 177; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l8a.clone();
s1i = l10i;
s0a = rt.array_load(&s0a, s1i)?.r();
l11a = s0a.take();
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l4a.clone();
rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = l1a.clone();
s1i = 35i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l11a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 157; continue 'run; }
pc = 150; continue 'run;
}
150 => {
s0a = l1a.clone();
s1i = 32i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 157; continue 'run;
}
157 => {
s0a = l1a.clone();
s1a = l11a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l10i = l10i.wrapping_add(1i32);
pc = 112; continue 'run;
}
177 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getComments", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 255; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "comments", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 200; continue 'run;
}
200 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 255; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l8a = s0a.take();
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l4a.clone();
rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = l1a.clone();
s1a = Some(rt.intern("# "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 200; continue 'run;
}
255 => {
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l4a.clone();
rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = l6a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s3i = l3i;
s4a = l4a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern(","));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 298; continue 'run; }
pc = 291; continue 'run;
}
291 => {
s0a = l1a.clone();
s1i = 10i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 298; continue 'run;
}
298 => {
pc = 55; continue 'run;
}
301 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setLength", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 343; continue 'run; }
pc = 319; continue 'run;
}
319 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setLength", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 10i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1i = l2i;
s2a = l4a.clone();
rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
pc = 343; continue 'run;
}
343 => {
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 350; continue 'run;
}
350 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "indexOf", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c145::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "lastIndexOf", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c146::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "()Ljava/util/ListIterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m22, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "(I)Ljava/util/ListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m22, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s2i = l2i;
s0a = rt.invoke(Call::Interface, "java/util/List", "subList", "(II)Ljava/util/List;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 26; continue 'run;
}
60 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("ConfigList is immutable, you can't call List.'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("add"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("add"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("addAll"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("addAll"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("clear"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("remove"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("remove"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("removeAll"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("retainAll"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("set"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s3a)?.r();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
s3a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s3a)?.r();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigList", "value", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c139::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m0_com_typesafe_config::c50::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "newCopy", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "relativized", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "unwrapped", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "remove", "(I)Lcom/typesafe/config/ConfigValue;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/ConfigValue")?;
rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "add", "(ILcom/typesafe/config/ConfigValue;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/ConfigValue")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "set", "(ILcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/ConfigValue;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "get", "(I)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "add", "(Lcom/typesafe/config/ConfigValue;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "replaceChild", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigList").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c148::m29, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfigList",
    super_name: "com/typesafe/config/impl/AbstractConfigValue",
    interfaces: &["com/typesafe/config/ConfigList", "com/typesafe/config/impl/Container", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;Lcom/typesafe/config/impl/ResolveStatus;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/ResolveStatus;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "valueType", descriptor: "()Lcom/typesafe/config/ConfigValueType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolveStatus", descriptor: "()Lcom/typesafe/config/impl/ResolveStatus;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChild", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasDescendant", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "modify", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue$NoExceptionsModifier;Lcom/typesafe/config/impl/ResolveStatus;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "modifyMayThrow", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue$Modifier;Lcom/typesafe/config/impl/ResolveStatus;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveSubstitutions", descriptor: "(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult<+Lcom/typesafe/config/impl/SimpleConfigList;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "relativized", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canEqual", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapListIterator", descriptor: "(Ljava/util/ListIterator;)Ljava/util/ListIterator;", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/ListIterator<Lcom/typesafe/config/impl/AbstractConfigValue;>;)Ljava/util/ListIterator<Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Ljava/util/ListIterator;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/ListIterator<Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/ListIterator<Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(II)Ljava/util/List<Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "()[Ljava/lang/Object;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>([TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "weAreImmutable", descriptor: "(Ljava/lang/String;)Ljava/lang/UnsupportedOperationException;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/typesafe/config/ConfigValue;)Z", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILcom/typesafe/config/ConfigValue;)V", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+Lcom/typesafe/config/ConfigValue;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILjava/util/Collection;)Z", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/Collection<+Lcom/typesafe/config/ConfigValue;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concatenate", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigList;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativized", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigList;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChild", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/lang/String;)Ljava/lang/UnsupportedOperationException;", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "value", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] } }, FieldInfo { name: "resolved", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
