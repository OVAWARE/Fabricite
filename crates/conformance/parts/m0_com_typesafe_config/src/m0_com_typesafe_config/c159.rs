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
rt.put_field("com/typesafe/config/impl/SimpleIncluder", "fallback", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = None;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s1a)?.r();
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluder", "include", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("java/net/URL") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
match rt.invoke(Call::Special, "java/net/URL", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
pc = 15; continue 'run;
}
12 => {
l3a = s0a.take();
s0a = None;
l2a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 25; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleIncluder$RelativeNameSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c158::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "parseOptions", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/MalformedURLException") { s0a = Some(thrown.0); pc = 12; continue 'run; } return Err(thrown); }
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
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 44; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigIncluderURL"));
if s0i == 0 { pc = 44; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigIncluderURL")?;
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluderURL", "includeURL", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/net/URL;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
44 => {
s0a = l3a.clone();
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "parseOptions", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c18::m37, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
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
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 44; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigIncluderFile"));
if s0i == 0 { pc = 44; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigIncluderFile")?;
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluderFile", "includeFile", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/io/File;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
44 => {
s0a = l3a.clone();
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "parseOptions", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c18::m41, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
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
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 44; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigIncluderClasspath"));
if s0i == 0 { pc = 44; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigIncluderClasspath")?;
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluderClasspath", "includeResources", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
44 => {
s0a = l3a.clone();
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
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "parseOptions", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c18::m53, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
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
if !Rt::strings_equal(&s0a, &s1a) { pc = 15; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("trying to create includer cycle"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 25; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 50; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleIncluder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleIncluder", "fallback", "Lcom/typesafe/config/ConfigIncluder;", &s2a)?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluder", "withFallback", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigIncluder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c159::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleIncluder")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c159::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern(".conf"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 27; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1a = Some(rt.intern(".json"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 27; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s1a = Some(rt.intern(".properties"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/SimpleIncluder$NameSource", "nameToParseable", "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getAllowMissing", "()Z", &[Value::R(s2a.clone())])?.i();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "parse", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 574; continue 'run;
}
62 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(".conf"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/SimpleIncluder$NameSource", "nameToParseable", "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(".json"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/SimpleIncluder$NameSource", "nameToParseable", "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(".properties"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/SimpleIncluder$NameSource", "nameToParseable", "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l8a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m38, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 185; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l9a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 228; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0a = l4a.clone();
s1a = l4a.clone();
s1a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = 0i32;
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "parse", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0i = 1i32;
l7i = s0i;
pc = 228; continue 'run;
}
216 => {
l10a = s0a.take();
s0a = l8a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 228; continue 'run;
}
228 => {
s0a = l9a.clone();
if s0a.is_none() { pc = 241; continue 'run; }
pc = 233; continue 'run;
}
233 => {
s0a = l9a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 294; continue 'run; }
pc = 241; continue 'run;
}
241 => {
s0a = l5a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2i = 0i32;
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "parse", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l10a = s0a.take();
s0a = l3a.clone();
s1a = l10a.clone();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0i = 1i32;
l7i = s0i;
pc = 294; continue 'run;
}
282 => {
l10a = s0a.take();
s0a = l8a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 294; continue 'run;
}
294 => {
s0a = l9a.clone();
if s0a.is_none() { pc = 307; continue 'run; }
pc = 299; continue 'run;
}
299 => {
s0a = l9a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "PROPERTIES", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 360; continue 'run; }
pc = 307; continue 'run;
}
307 => {
s0a = l6a.clone();
s1a = l6a.clone();
s1a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s2i = 0i32;
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s2a = match rt.get_static("com/typesafe/config/ConfigSyntax", "PROPERTIES", "Lcom/typesafe/config/ConfigSyntax;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigParseable", "parse", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
l10a = s0a.take();
s0a = l3a.clone();
s1a = l10a.clone();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
l3a = s0a.take();
s0i = 1i32;
l7i = s0i;
pc = 360; continue 'run;
}
348 => {
l10a = s0a.take();
s0a = l8a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 360; continue 'run;
}
360 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getAllowMissing", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 527; continue 'run; }
pc = 367; continue 'run;
}
367 => {
s0i = l7i;
if s0i != 0 { pc = 527; continue 'run; }
pc = 372; continue 'run;
}
372 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 405; continue 'run; }
pc = 378; continue 'run;
}
378 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Did not find '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' with any extension (.conf, .json, .properties); exceptions should have been logged above."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 405; continue 'run;
}
405 => {
s0a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 425; continue 'run; }
pc = 415; continue 'run;
}
415 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should not be reached: nothing found but no exceptions thrown"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
425 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l10a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
pc = 443; continue 'run;
}
443 => {
s0a = l11a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 487; continue 'run; }
pc = 453; continue 'run;
}
453 => {
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Throwable")?;
l12a = s0a.take();
s0a = l10a.clone();
s1a = l12a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Throwable", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l10a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 443; continue 'run;
}
487 => {
s0a = l10a.clone();
s1a = l10a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setLength", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("com/typesafe/config/ConfigException$IO")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s2a.clone())]))?.r();
s3a = l10a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l8a.clone();
s5i = 0i32;
s4a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/Throwable")?;
rt.enter(crate::m0_com_typesafe_config::c7::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
527 => {
s0i = l7i;
if s0i != 0 { pc = 574; continue 'run; }
pc = 532; continue 'run;
}
532 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 574; continue 'run; }
pc = 538; continue 'run;
}
538 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Did not find '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' with any extension (.conf, .json, .properties); but '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' is allowed to be missing. Exceptions from load attempts should have been logged above."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 574; continue 'run;
}
574 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$IO") { s0a = Some(thrown.0); pc = 216; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$IO") { s0a = Some(thrown.0); pc = 282; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$IO") { s0a = Some(thrown.0); pc = 348; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/FullIncluder"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/FullIncluder")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleIncluder$Proxy")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c157::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleIncluder",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/impl/FullIncluder"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clearForInclude", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseOptions;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "include", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeWithoutFallback", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeURL", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/net/URL;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeURLWithoutFallback", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/net/URL;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeFile", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/io/File;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeFileWithoutFallback", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/io/File;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeResources", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeResourceWithoutFallback", descriptor: "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigIncluder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromBasename", descriptor: "(Lcom/typesafe/config/impl/SimpleIncluder$NameSource;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeFull", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/impl/FullIncluder;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "fallback", descriptor: "Lcom/typesafe/config/ConfigIncluder;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
