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
rt.enter(crate::m0_com_typesafe_config::c119::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableResources", "postConstruct", "(Lcom/typesafe/config/ConfigParseOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("reader() should not be called on resources"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getClassLoader", "()Ljava/lang/ClassLoader;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("null class loader; pass in a class loader or use Thread.currentThread().setContextClassLoader()"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
19 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/ClassLoader", "getResources", "(Ljava/lang/String;)Ljava/util/Enumeration;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Enumeration", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 109; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 79; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Loading config from class loader "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" but there were no resources called "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
pc = 79; continue 'run;
}
79 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("resource not found on classpath: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
109 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m38, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
pc = 115; continue 'run;
}
115 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Enumeration", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 222; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Enumeration", "nextElement", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/net/URL")?;
l6a = s0a.take();
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 190; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Loading config from resource '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' URL "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" from class loader "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
pc = 190; continue 'run;
}
190 => {
s0a = l6a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s2a)?.r();
s3a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parseValue", "()Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l5a.clone();
s1a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 115; continue 'run;
}
222 => {
s0a = l5a.clone();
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m17, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
s1i = 47i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l1i = s0i;
s0i = l1i;
if s0i >= 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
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
s1a = Some(rt.intern("/"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableResources", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable$ParseableResources").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c115::m4, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 51; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableResources", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("/"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableResources", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m5, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableResources", "resource", "Ljava/lang/String;", &s1a)?.r();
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

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableResources", "rawParseValue", "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Parseable$ParseableResources",
    super_name: "com/typesafe/config/impl/Parseable",
    interfaces: &["com/typesafe/config/impl/Parseable$Relativizer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "()Ljava/io/Reader;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "guessSyntax", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseable;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createOrigin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "resource", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
