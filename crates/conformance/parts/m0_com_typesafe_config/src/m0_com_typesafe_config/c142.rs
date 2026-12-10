#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfig", "object", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/typesafe/config/ConfigResolveOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c35::m1, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolve", "(Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolveWith", "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.init("com/typesafe/config/ConfigResolveOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c35::m1, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolveWith", "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3a: Ref = None;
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfig")?;
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c127::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
rt.enter(crate::m0_com_typesafe_config::c142::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "peekPath", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 26; continue 'run;
}
17 => {
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
26 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$NotResolved") { s0a = Some(thrown.0); pc = 17; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 26; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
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

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 130; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l5a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m19, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 73; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l7a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "prepend", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
pc = 73; continue 'run;
}
73 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 95; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s1a = l7a.clone();
s2a = l6a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
pc = 127; continue 'run;
}
95 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNull"));
if s0i == 0 { pc = 106; continue 'run; }
pc = 103; continue 'run;
}
103 => {
pc = 127; continue 'run;
}
106 => {
s0a = l0a.clone();
s1a = rt.new_object("java/util/AbstractMap$SimpleImmutableEntry")?;
s2a = s1a.clone(); 
s3a = l7a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l6a.clone();
rt.invoke(Call::Special, "java/util/AbstractMap$SimpleImmutableEntry", "<init>", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 127; continue 'run;
}
127 => {
pc = 10; continue 'run;
}
130 => {
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = None;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s2a)?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut s1a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 38; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$Null")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l1a.clone();
if s4a.is_none() { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s4a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
pc = 34; continue 'run;
}
33 => {
s4a = None;
pc = 34; continue 'run;
}
34 => {
rt.enter(crate::m0_com_typesafe_config::c10::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
38 => {
s0a = l0a.clone();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "peekAssumingResolved", "(Ljava/lang/String;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$Missing")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c8::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
29 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 41; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l4a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 94; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 94; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 94; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l4a.clone();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
94 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 26; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = match rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2a = match rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l3a.clone();
s4i = 0i32;
s5a = l3a.clone();
s5i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "length", "()I", &[Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s6a = l5a.clone();
s6i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "length", "()I", &[Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s5i = s5i.wrapping_sub(s6i);
s3a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "subPath", "(II)Lcom/typesafe/config/impl/Path;", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l6a = s0a.take();
s0i = match rt.get_static("com/typesafe/config/impl/SimpleConfig", "$assertionsDisabled", "Z") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 74; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 74; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = match rt.new_object("java/lang/AssertionError") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
74 => {
s0a = l6a.clone();
s1a = l5a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = match rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
84 => {
l4a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$NotResolved") { s0a = Some(thrown.0); pc = 84; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$NotResolved") { s0a = Some(thrown.0); pc = 84; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
s2a = None;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s2a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "BOOLEAN", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNumber")?;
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
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m24, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "unwrapped", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m24, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "intValueRangeChecked", "(Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getNumber", "(Ljava/lang/String;)Ljava/lang/Number;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getNumber", "(Ljava/lang/String;)Ljava/lang/Number;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l2a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s3a = l3a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m53, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigList")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l2a = s0a.take();
s0a = l2a.clone();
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getObject", "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "toConfig", "()Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = None;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0j = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getLong", "(Ljava/lang/String;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
s0a = match rt.invoke(Call::Static, "java/math/BigInteger", "valueOf", "(J)Ljava/math/BigInteger;", &[Value::J(s0j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
pc = 43; continue 'run;
}
21 => {
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m74, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l2a = s0a.take();
pc = 43; continue 'run;
}
43 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/math/BigInteger", "signum", "()I", &[Value::R(s0a.clone())])?.i();
if s0i >= 0 { pc = 84; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Attempt to construct memory size with negative number: "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l2a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
84 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$WrongType") { s0a = Some(thrown.0); pc = 21; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getList", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 205; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 78; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/math/BigInteger", "valueOf", "(J)Ljava/math/BigInteger;", &[Value::J(s0j)])?.r();
l6a = s0a.take();
pc = 149; continue 'run;
}
78 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 121; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l7a = s0a.take();
s0a = l7a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m74, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l6a = s0a.take();
pc = 149; continue 'run;
}
121 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = Some(rt.intern("memory size string or number of bytes"));
s5a = l5a.clone();
s5a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
149 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/math/BigInteger", "signum", "()I", &[Value::R(s0a.clone())])?.i();
if s0i >= 0 { pc = 193; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Attempt to construct ConfigMemorySize with negative number: "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l6a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
193 => {
s0a = l2a.clone();
s1a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 22; continue 'run;
}
205 => {
s0a = l2a.clone();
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
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/ConfigMemorySize").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c26::m1, &[Value::R(s0a.clone())]))?.r();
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
let mut s0j: i64 = 0i64;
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
s2a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDuration", "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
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
let mut s0j: i64 = 0i64;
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
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDuration", "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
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
let mut l4j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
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
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s1j = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m73, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.j();
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "convert", "(JLjava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.j();
l4j = s0j;
s0j = l4j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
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
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0j = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m73, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.j();
l3j = s0j;
s0j = l3j;
s0a = rt.invoke(Call::Static, "java/time/Duration", "ofNanos", "(J)Ljava/time/Duration;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m71, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDuration", "(Ljava/lang/String;)Ljava/time/Duration;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
6 => {
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getPeriod", "(Ljava/lang/String;)Ljava/time/Period;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$BadValue") { s0a = Some(thrown.0); pc = 6; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getList", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 151; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l7a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 65; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l7a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
pc = 65; continue 'run;
}
65 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 136; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("list of "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l2a.clone();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("list of "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6a = l7a.clone();
s6a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s6a.clone())])?.r();
s6a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
136 => {
s0a = l3a.clone();
s1a = l7a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 24; continue 'run;
}
151 => {
s0a = l3a.clone();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "BOOLEAN", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 25; continue 'run;
}
25 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNumber")?;
s2a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "intValueRangeChecked", "(Ljava/lang/String;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 25; continue 'run;
}
69 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getNumberList", "(Ljava/lang/String;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s1j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s1a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s1j)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 22; continue 'run;
}
62 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getNumberList", "(Ljava/lang/String;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s1d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s1a.clone())])?.d();
s1a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s1d)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 22; continue 'run;
}
62 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigString")?;
l6a = s0a.take();
s0a = l4a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s3a = l1a.clone();
s4a = l6a.clone();
s1a = rt.enter(crate::m0_com_typesafe_config::c142::m53, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 26; continue 'run;
}
67 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s0a = match rt.invoke(Call::Static, "java/lang/Enum", "valueOf", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
l5a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getEnumConstants", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Enum;")?;
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 88; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l7a.clone();
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
pc = 55; continue 'run;
}
55 => {
s0i = l10i;
s1i = l9i;
if s0i >= s1i { pc = 88; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l8a.clone();
s1i = l10i;
s0a = rt.array_load(&s0a, s1i)?.r();
l11a = s0a.take();
s0a = l6a.clone();
s1a = l11a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Enum", "name", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l10i = l10i.wrapping_add(1i32);
pc = 55; continue 'run;
}
88 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = Some(rt.intern("The enum class %s has no constant of the name '%s' (should be one of %s.)"));
s5i = 3i32;
s5a = rt.new_ref_array("java/lang/Object", s5i)?;
s6a = s5a.clone(); 
s7i = 0i32;
s8a = l2a.clone();
s8a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s8a.clone())])?.r();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
s6a = s5a.clone(); 
s7i = 1i32;
s8a = l4a.clone();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
s6a = s5a.clone(); 
s7i = 2i32;
s8a = l6a.clone();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
s4a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 18; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getList", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 148; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l7a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 65; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l7a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
pc = 65; continue 'run;
}
65 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 136; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("list of "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l2a.clone();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("list of "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6a = l7a.clone();
s6a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s6a.clone())])?.r();
s6a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
136 => {
s0a = l3a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 24; continue 'run;
}
148 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getObjectList", "(Ljava/lang/String;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigObject")?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 22; continue 'run;
}
61 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getList", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 22; continue 'run;
}
61 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "find", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m37, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s2a = l2a.clone();
s3a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m0_com_typesafe_config::c142::m116, descriptor: "(Lcom/typesafe/config/ConfigValue;Ljava/lang/String;Ljava/math/BigInteger;)Ljava/lang/Long;", is_static: false }, vec![Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/stream/Collectors", "toList", "()Ljava/util/stream/Collector;", &[])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/math/BigInteger", "bitLength", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 64i32;
if s0i >= s1i { pc = 17; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0j = rt.invoke(Call::Virtual, "java/math/BigInteger", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l3a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("size-in-bytes value is out of range for a 64-bit long: '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m37, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m0_com_typesafe_config::c26::m1, descriptor: "(Ljava/math/BigInteger;)Lcom/typesafe/config/ConfigMemorySize;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/stream/Collectors", "toList", "()Ljava/util/stream/Collector;", &[])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getList", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 189; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 96; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l2a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Number")?;
s1j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s2a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "convert", "(JLjava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
l7a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 186; continue 'run;
}
96 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 158; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l7a = s0a.take();
s0a = l2a.clone();
s1a = l7a.clone();
s2a = l6a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s1j = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m73, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.j();
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0j = rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "convert", "(JLjava/util/concurrent/TimeUnit;)J", &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
l8a = s0a.take();
s0a = l3a.clone();
s1a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 186; continue 'run;
}
158 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = Some(rt.intern("duration string or number of milliseconds"));
s5a = l6a.clone();
s5a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
186 => {
pc = 24; continue 'run;
}
189 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDurationList", "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 31; continue 'run;
}
31 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Long")?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s1j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s1a = rt.invoke(Call::Static, "java/time/Duration", "ofNanos", "(J)Ljava/time/Duration;", &[Value::J(s1j)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 31; continue 'run;
}
71 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDurationList", "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getDurationList", "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m66(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "toConfig", "()Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfig"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfig")?;
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 41i32;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Config("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfig", "object", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l1i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l1i;
if s0i < 0 { pc = 33; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLetter", "(C)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 27; continue 'run; }
pc = 24; continue 'run;
}
24 => {
pc = 33; continue 'run;
}
27 => {
l1i = l1i.wrapping_add(-1i32);
pc = 7; continue 'run;
}
33 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m70, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
l5a = s0a.take();
s0a = l3a.clone();
s1i = 0i32;
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l5a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 77; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("No number in period value '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
77 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i <= s1i { pc = 118; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l5a.clone();
s1a = Some(rt.intern("s"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 118; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("s"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 118; continue 'run;
}
118 => {
s0a = l5a.clone();
s1a = Some(rt.intern(""));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 148; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l5a.clone();
s1a = Some(rt.intern("d"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 148; continue 'run; }
pc = 138; continue 'run;
}
138 => {
s0a = l5a.clone();
s1a = Some(rt.intern("days"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 156; continue 'run; }
pc = 148; continue 'run;
}
148 => {
s0a = rt.get_static("java/time/temporal/ChronoUnit", "DAYS", "Ljava/time/temporal/ChronoUnit;")?.r();
l7a = s0a.take();
pc = 285; continue 'run;
}
156 => {
s0a = l5a.clone();
s1a = Some(rt.intern("w"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 176; continue 'run; }
pc = 166; continue 'run;
}
166 => {
s0a = l5a.clone();
s1a = Some(rt.intern("weeks"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 184; continue 'run; }
pc = 176; continue 'run;
}
176 => {
s0a = rt.get_static("java/time/temporal/ChronoUnit", "WEEKS", "Ljava/time/temporal/ChronoUnit;")?.r();
l7a = s0a.take();
pc = 285; continue 'run;
}
184 => {
s0a = l5a.clone();
s1a = Some(rt.intern("m"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 214; continue 'run; }
pc = 194; continue 'run;
}
194 => {
s0a = l5a.clone();
s1a = Some(rt.intern("mo"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 214; continue 'run; }
pc = 204; continue 'run;
}
204 => {
s0a = l5a.clone();
s1a = Some(rt.intern("months"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 222; continue 'run; }
pc = 214; continue 'run;
}
214 => {
s0a = rt.get_static("java/time/temporal/ChronoUnit", "MONTHS", "Ljava/time/temporal/ChronoUnit;")?.r();
l7a = s0a.take();
pc = 285; continue 'run;
}
222 => {
s0a = l5a.clone();
s1a = Some(rt.intern("y"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 242; continue 'run; }
pc = 232; continue 'run;
}
232 => {
s0a = l5a.clone();
s1a = Some(rt.intern("years"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 250; continue 'run; }
pc = 242; continue 'run;
}
242 => {
s0a = rt.get_static("java/time/temporal/ChronoUnit", "YEARS", "Ljava/time/temporal/ChronoUnit;")?.r();
l7a = s0a.take();
pc = 285; continue 'run;
}
250 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse time unit '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l4a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("' (try d, w, mo, y)"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
285 => {
s0a = l6a.clone();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l7a.clone();
s0a = match rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m72, &[Value::I(s0i), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
296 => {
l8a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse duration number '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l6a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 296; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/time/temporal/ChronoUnit", "isTimeBased", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/time/DateTimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" cannot be converted to a java.time.Period"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/time/DateTimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
34 => {
s0a = rt.get_static("com/typesafe/config/impl/SimpleConfig$1", "$SwitchMap$java$time$temporal$ChronoUnit", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/time/temporal/ChronoUnit", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 72, 2i32 => 77, 3i32 => 82, 4i32 => 87, _ => 92 }; continue 'run;
}
72 => {
s0i = l0i;
s0a = rt.invoke(Call::Static, "java/time/Period", "ofDays", "(I)Ljava/time/Period;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
77 => {
s0i = l0i;
s0a = rt.invoke(Call::Static, "java/time/Period", "ofWeeks", "(I)Ljava/time/Period;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
82 => {
s0i = l0i;
s0a = rt.invoke(Call::Static, "java/time/Period", "ofMonths", "(I)Ljava/time/Period;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
87 => {
s0i = l0i;
s0a = rt.invoke(Call::Static, "java/time/Period", "ofYears", "(I)Ljava/time/Period;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
92 => {
s0a = rt.new_object("java/time/DateTimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" cannot be converted to a java.time.Period"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/time/DateTimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l8j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m70, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
l5a = s0a.take();
s0a = l3a.clone();
s1i = 0i32;
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l5a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = None;
l7a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 80; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("No number in duration value '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
80 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i <= s1i { pc = 121; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l5a.clone();
s1a = Some(rt.intern("s"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 121; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("s"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 121; continue 'run;
}
121 => {
s0a = l5a.clone();
s1a = Some(rt.intern(""));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 161; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = l5a.clone();
s1a = Some(rt.intern("ms"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 161; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l5a.clone();
s1a = Some(rt.intern("millis"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 161; continue 'run; }
pc = 151; continue 'run;
}
151 => {
s0a = l5a.clone();
s1a = Some(rt.intern("milliseconds"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 169; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "MILLISECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
169 => {
s0a = l5a.clone();
s1a = Some(rt.intern("us"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 199; continue 'run; }
pc = 179; continue 'run;
}
179 => {
s0a = l5a.clone();
s1a = Some(rt.intern("micros"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 199; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0a = l5a.clone();
s1a = Some(rt.intern("microseconds"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 207; continue 'run; }
pc = 199; continue 'run;
}
199 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "MICROSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
207 => {
s0a = l5a.clone();
s1a = Some(rt.intern("ns"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 237; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0a = l5a.clone();
s1a = Some(rt.intern("nanos"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 237; continue 'run; }
pc = 227; continue 'run;
}
227 => {
s0a = l5a.clone();
s1a = Some(rt.intern("nanoseconds"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 245; continue 'run; }
pc = 237; continue 'run;
}
237 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "NANOSECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
245 => {
s0a = l5a.clone();
s1a = Some(rt.intern("d"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 265; continue 'run; }
pc = 255; continue 'run;
}
255 => {
s0a = l5a.clone();
s1a = Some(rt.intern("days"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 273; continue 'run; }
pc = 265; continue 'run;
}
265 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "DAYS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
273 => {
s0a = l5a.clone();
s1a = Some(rt.intern("h"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 293; continue 'run; }
pc = 283; continue 'run;
}
283 => {
s0a = l5a.clone();
s1a = Some(rt.intern("hours"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 301; continue 'run; }
pc = 293; continue 'run;
}
293 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "HOURS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
301 => {
s0a = l5a.clone();
s1a = Some(rt.intern("s"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 321; continue 'run; }
pc = 311; continue 'run;
}
311 => {
s0a = l5a.clone();
s1a = Some(rt.intern("seconds"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 329; continue 'run; }
pc = 321; continue 'run;
}
321 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "SECONDS", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
329 => {
s0a = l5a.clone();
s1a = Some(rt.intern("m"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 349; continue 'run; }
pc = 339; continue 'run;
}
339 => {
s0a = l5a.clone();
s1a = Some(rt.intern("minutes"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 357; continue 'run; }
pc = 349; continue 'run;
}
349 => {
s0a = rt.get_static("java/util/concurrent/TimeUnit", "MINUTES", "Ljava/util/concurrent/TimeUnit;")?.r();
l7a = s0a.take();
pc = 392; continue 'run;
}
357 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse time unit '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l4a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("' (try ns, us, ms, s, m, h, d)"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
392 => {
s0a = l6a.clone();
s1a = Some(rt.intern("[+-]?[0-9]+"));
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 413; continue 'run; }
pc = 402; continue 'run;
}
402 => {
s0a = l7a.clone();
s1a = l6a.clone();
s1j = match rt.invoke(Call::Static, "java/lang/Long", "parseLong", "(Ljava/lang/String;)J", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
s0j = match rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toNanos", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
return Ok(Value::J(s0j));
}
413 => {
s0a = l7a.clone();
s1j = 1i64;
s0j = match rt.invoke(Call::Virtual, "java/util/concurrent/TimeUnit", "toNanos", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
l8j = s0j;
s0a = l6a.clone();
s0d = match rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.d();
s1j = l8j;
s1d = s1j as f64;
s0d = s0d * s1d;
s0j = s0d as i64;
return Ok(Value::J(s0j));
}
432 => {
l8a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse duration number '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l6a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 432; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 432; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m70, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1i = 0i32;
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l4a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 73; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("No number in size-in-bytes value '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
73 => {
s0a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig$MemoryUnit").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c141::m4, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_some() { pc = 120; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse size-in-bytes unit '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l4a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("' (try k, K, kB, KiB, kilobytes, kibibytes)"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
120 => {
s0a = l5a.clone();
s1a = Some(rt.intern("[0-9]+"));
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 152; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = l6a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "bytes", "Ljava/math/BigInteger;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.new_object("java/math/BigInteger") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3a = l5a.clone();
match rt.invoke(Call::Special, "java/math/BigInteger", "<init>", "(Ljava/lang/String;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/math/BigInteger", "multiply", "(Ljava/math/BigInteger;)Ljava/math/BigInteger;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l7a = s0a.take();
pc = 185; continue 'run;
}
152 => {
s0a = match rt.new_object("java/math/BigDecimal") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l6a.clone();
s2a = match rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "bytes", "Ljava/math/BigInteger;", &s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/math/BigInteger;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = match rt.new_object("java/math/BigDecimal") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3a = l5a.clone();
match rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/math/BigDecimal", "multiply", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l8a = s0a.take();
s0a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "java/math/BigDecimal", "toBigInteger", "()Ljava/math/BigInteger;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l7a = s0a.take();
pc = 185; continue 'run;
}
185 => {
s0a = l7a.clone();
return Ok(Value::R(s0a.clone()));
}
188 => {
l7a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BadValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Could not parse size-in-bytes number '"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l5a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern("'"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 188; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "peekPath", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/typesafe/config/ConfigException$ValidationProblem")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
s5a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c14::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 52; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("object with keys "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "keySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
42 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m77, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m77, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("No setting at '"));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("', expecting: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m76, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m78, &[Value::R(s1a.clone())]))?.r();
s2a = l2a.clone();
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m79, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Wrong value type at '"));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l3a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("', expecting: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern(" but got: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
s4a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m78, &[Value::R(s4a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m76, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m83(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m78, &[Value::R(s1a.clone())]))?.r();
s2a = l2a.clone();
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m82, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 20; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 1i32;
pc = 21; continue 'run;
}
20 => {
s0i = 0i32;
pc = 21; continue 'run;
}
21 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0i = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m85, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
12 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m87, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m85, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 34; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
32 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
34 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 59; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i != 0 { pc = 55; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigObject"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
57 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
59 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 68; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
68 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigString"));
if s0i == 0 { pc = 77; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
77 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 87; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
87 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 11; continue 'run;
}
11 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 127; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l6a = s0a.take();
s0a = l0a.clone();
if s0a.is_none() { pc = 63; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m19, &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "prepend", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
pc = 70; continue 'run;
}
63 => {
s0a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m19, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
pc = 70; continue 'run;
}
70 => {
s0a = l2a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "get", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_some() { pc = 106; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l3a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s2a = l7a.clone();
s3a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s3a.clone())])?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m80, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 124; continue 'run;
}
106 => {
s0a = l7a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s2a = l8a.clone();
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m91, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 124; continue 'run;
}
124 => {
pc = 11; continue 'run;
}
127 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 136; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 14; continue 'run;
}
14 => {
pc = 136; continue 'run;
}
17 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "get", "(I)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 136; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l7a = s0a.take();
s0a = l4a.clone();
s1a = l7a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m86, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 133; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l3a.clone();
s1a = l0a.clone();
s2a = l7a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("List at '"));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("' contains wrong value type, expecting list of "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l4a.clone();
s4a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m78, &[Value::R(s4a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern(" but got element of type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l7a.clone();
s4a = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m78, &[Value::R(s4a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m76, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 136; continue 'run;
}
133 => {
pc = 30; continue 'run;
}
136 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m86, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 138; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m88, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 145; continue 'run;
}
38 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
l5a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l5a.clone();
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m89, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 145; continue 'run;
}
76 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 145; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigObject"));
if s0i == 0 { pc = 145; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 128; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l5a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
s3a = l3a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m89, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 135; continue 'run;
}
128 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m83, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 135; continue 'run;
}
135 => {
pc = 145; continue 'run;
}
138 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m83, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 145; continue 'run;
}
145 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = 1i32;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfig")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("do not call checkValid() with an unresolved reference config, call Config#resolve(), see Config#resolve() API docs"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
29 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 53; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$NotResolved")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("need to Config#resolve() each config before using it, see the API docs for Config#resolve()"));
rt.enter(crate::m0_com_typesafe_config::c9::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
53 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 84; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = None;
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone())])?.r();
s3a = l4a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m88, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 175; continue 'run;
}
84 => {
s0a = l2a.clone();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.array_length(&s0a)?;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 95; continue 'run;
}
95 => {
s0i = l7i;
s1i = l6i;
if s0i >= s1i { pc = 175; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l8a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l9a = s0a.take();
s0a = l3a.clone();
s1a = l9a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m75, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 169; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = l0a.clone();
s1a = l9a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m75, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
if s0a.is_none() { pc = 156; continue 'run; }
pc = 142; continue 'run;
}
142 => {
s0a = l9a.clone();
s1a = l10a.clone();
s2a = l11a.clone();
s3a = l4a.clone();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m91, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 169; continue 'run;
}
156 => {
s0a = l4a.clone();
s1a = l10a.clone();
s2a = l9a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s3a.clone())])?.r();
rt.init("com/typesafe/config/impl/SimpleConfig").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c142::m80, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
pc = 169; continue 'run;
}
169 => {
l7i = l7i.wrapping_add(1i32);
pc = 95; continue 'run;
}
175 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 195; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$ValidationFailed")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c13::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
195 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m94(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withOnlyPath", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c142::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m95(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withoutPath", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c142::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m96(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
s4a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withValue", "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c142::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m97(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "atKey", "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "atKey", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "atPath", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m100(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m0_com_typesafe_config::c139::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "withValue", "(Ljava/lang/String;Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m102(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "atKey", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "withoutPath", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m104(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "withOnlyPath", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getValue", "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m106(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getConfig", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m107(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "getObject", "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m108(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolveWith", "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m109(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolveWith", "(Lcom/typesafe/config/Config;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolve", "(Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "resolve", "()Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "root", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m114(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "toFallbackValue", "()Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m116(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c142::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("com/typesafe/config/impl/SimpleConfig"));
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
rt.put_static("com/typesafe/config/impl/SimpleConfig", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfig",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/Config", "com/typesafe/config/impl/MergeableValue", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "()Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "(Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveWith", descriptor: "(Lcom/typesafe/config/Config;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveWith", descriptor: "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasPathPeek", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasPath", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasPathOrNull", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findPaths", descriptor: "(Ljava/util/Set;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigObject;)V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/Set<Ljava/util/Map$Entry<Ljava/lang/String;Lcom/typesafe/config/ConfigValue;>;>;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigObject;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<Ljava/util/Map$Entry<Ljava/lang/String;Lcom/typesafe/config/ConfigValue;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "throwIfNull", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findKey", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findKeyOrNull", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findOrNull", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "find", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "find", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findOrNull", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findOrNull", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIsNull", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBoolean", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getConfigNumber", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/ConfigNumber;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNumber", descriptor: "(Ljava/lang/String;)Ljava/lang/Number;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "(Ljava/lang/String;)I", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLong", descriptor: "(Ljava/lang/String;)J", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDouble", descriptor: "(Ljava/lang/String;)D", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getString", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getEnum", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Enum<TT;>;>(Ljava/lang/Class<TT;>;Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getObject", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getConfig", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnyRef", descriptor: "(Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBytes", descriptor: "(Ljava/lang/String;)Ljava/lang/Long;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBytesBigInteger", descriptor: "(Ljava/lang/String;)Ljava/math/BigInteger;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBytesListBigInteger", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/math/BigInteger;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMemorySize", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigMemorySize;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMilliseconds", descriptor: "(Ljava/lang/String;)Ljava/lang/Long;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getNanoseconds", descriptor: "(Ljava/lang/String;)Ljava/lang/Long;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getDuration", descriptor: "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)J", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDuration", descriptor: "(Ljava/lang/String;)Ljava/time/Duration;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPeriod", descriptor: "(Ljava/lang/String;)Ljava/time/Period;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTemporal", descriptor: "(Ljava/lang/String;)Ljava/time/temporal/TemporalAmount;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getHomogeneousUnwrappedList", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Ljava/util/List;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getBooleanList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getNumberList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getIntList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLongList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDoubleList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Double;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getStringList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getEnumList", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Enum<TT;>;>(Ljava/lang/Class<TT;>;Ljava/lang/String;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getEnumValue", descriptor: "(Ljava/lang/String;Ljava/lang/Class;Lcom/typesafe/config/ConfigValue;)Ljava/lang/Enum;", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<T:Ljava/lang/Enum<TT;>;>(Ljava/lang/String;Ljava/lang/Class<TT;>;Lcom/typesafe/config/ConfigValue;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getHomogeneousWrappedList", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Ljava/util/List;", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<T::Lcom/typesafe/config/ConfigValue;>(Ljava/lang/String;Lcom/typesafe/config/ConfigValueType;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getObjectList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Lcom/typesafe/config/ConfigObject;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getConfigList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<+Lcom/typesafe/config/Config;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getAnyRefList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<+Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getBytesList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toLong", descriptor: "(Ljava/math/BigInteger;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Ljava/lang/Long;", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMemorySizeList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Lcom/typesafe/config/ConfigMemorySize;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDurationList", descriptor: "(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)Ljava/util/List;", is_static: false, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/util/concurrent/TimeUnit;)Ljava/util/List<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDurationList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/time/Duration;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMillisecondsList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getNanosecondsList", descriptor: "(Ljava/lang/String;)Ljava/util/List;", is_static: false, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Ljava/util/List<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toFallbackValue", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m66 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnits", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parsePeriod", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Ljava/time/Period;", is_static: true, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "periodOf", descriptor: "(ILjava/time/temporal/ChronoUnit;)Ljava/time/Period;", is_static: true, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseDuration", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)J", is_static: true, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseBytes", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Ljava/math/BigInteger;", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peekPath", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addProblem", descriptor: "(Ljava/util/List;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)V", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getDesc", descriptor: "(Lcom/typesafe/config/ConfigValueType;)Ljava/lang/String;", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDesc", descriptor: "(Lcom/typesafe/config/ConfigValue;)Ljava/lang/String;", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addMissing", descriptor: "(Ljava/util/List;Ljava/lang/String;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V", is_static: true, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Ljava/lang/String;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addMissing", descriptor: "(Ljava/util/List;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V", is_static: true, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addMissing", descriptor: "(Ljava/util/List;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigOrigin;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addWrongType", descriptor: "(Ljava/util/List;Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V", is_static: true, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addWrongType", descriptor: "(Ljava/util/List;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V", is_static: true, code: Some(m83 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addWrongType", descriptor: "(Ljava/util/List;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "couldBeNull", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "haveCompatibleTypes", descriptor: "(Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "haveCompatibleTypes", descriptor: "(Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkValidObject", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/AbstractConfigObject;Ljava/util/List;)V", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/AbstractConfigObject;Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkListCompatibility", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/SimpleConfigList;Lcom/typesafe/config/impl/SimpleConfigList;Ljava/util/List;)V", is_static: true, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/SimpleConfigList;Lcom/typesafe/config/impl/SimpleConfigList;Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkValid", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/AbstractConfigValue;Ljava/util/List;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValueType;Lcom/typesafe/config/impl/AbstractConfigValue;Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkValid", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;Ljava/util/List;)V", is_static: true, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;Ljava/util/List<Lcom/typesafe/config/ConfigException$ValidationProblem;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isResolved", descriptor: "()Z", is_static: false, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkValid", descriptor: "(Lcom/typesafe/config/Config;[Ljava/lang/String;)V", is_static: false, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOnlyPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m94 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withoutPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m95 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withValue", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m96 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m97 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m100 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withValue", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m102 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withoutPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOnlyPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m104 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getConfig", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m106 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getObject", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m107 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveWith", descriptor: "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m108 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveWith", descriptor: "(Lcom/typesafe/config/Config;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m109 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "(Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "()Lcom/typesafe/config/Config;", is_static: false, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "()Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigMergeable;", is_static: false, code: Some(m114 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toFallbackValue", descriptor: "()Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getBytesList$0", descriptor: "(Lcom/typesafe/config/ConfigValue;Ljava/lang/String;Ljava/math/BigInteger;)Ljava/lang/Long;", is_static: false, code: Some(m116 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "object", descriptor: "Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
