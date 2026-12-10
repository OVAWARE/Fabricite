#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("description may not be null"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", &s0a, Value::R(s1a.clone()))?;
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
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = -1i32;
s4i = -1i32;
s5a = rt.get_static("com/typesafe/config/impl/OriginType", "GENERIC", "Lcom/typesafe/config/impl/OriginType;")?.r();
s6a = None;
s7a = None;
s8a = None;
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("java/io/File") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
match rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/io/File", "toURI", "()Ljava/net/URI;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/net/URI", "toURL", "()Ljava/net/URL;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
pc = 24; continue 'run;
}
21 => {
l2a = s0a.take();
s0a = None;
l1a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = -1i32;
s4i = -1i32;
s5a = rt.get_static("com/typesafe/config/impl/OriginType", "FILE", "Lcom/typesafe/config/impl/OriginType;")?.r();
s6a = l1a.clone();
s7a = None;
s8a = None;
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/MalformedURLException") { s0a = Some(thrown.0); pc = 21; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = -1i32;
s4i = -1i32;
s5a = rt.get_static("com/typesafe/config/impl/OriginType", "URL", "Lcom/typesafe/config/impl/OriginType;")?.r();
s6a = l1a.clone();
s7a = None;
s8a = None;
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" @ "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 36; continue 'run;
}
34 => {
s0a = l0a.clone();
l2a = s0a.take();
pc = 36; continue 'run;
}
36 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3i = -1i32;
s4i = -1i32;
s5a = rt.get_static("com/typesafe/config/impl/OriginType", "RESOURCE", "Lcom/typesafe/config/impl/OriginType;")?.r();
s6a = l1a.clone();
if s6a.is_none() { pc = 57; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s6a = l1a.clone();
s6a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
pc = 58; continue 'run;
}
57 => {
s6a = None;
pc = 58; continue 'run;
}
58 => {
s7a = l0a.clone();
s8a = None;
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s2a)?.r();
s3i = l1i;
s4i = l1i;
s5a = l0a.clone();
s5a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s5a)?.r();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s6a)?.r();
s7a = l0a.clone();
s7a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s7a)?.r();
s8a = l0a.clone();
s8a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s8a)?.r();
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s3a)?.i();
s4a = l0a.clone();
s4i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s4a)?.i();
s5a = l0a.clone();
s5a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s5a)?.r();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s6a)?.r();
s7a = l0a.clone();
s7a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s7a)?.r();
s8a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s3a)?.r();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s3a)?.r();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
if s0i >= 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 53; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(": "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(": "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern("-"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigOrigin"));
if s0i == 0 { pc = 93; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 91; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 91; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 91; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0i = 1i32;
pc = 92; continue 'run;
}
91 => {
s0i = 0i32;
pc = 92; continue 'run;
}
92 => {
return Ok(Value::I(s0i));
}
93 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 41i32;
s1i = 41i32;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/OriginType", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 67; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 87; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
pc = 87; continue 'run;
}
87 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("ConfigOrigin("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s1a)?.r();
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

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
return Ok(Value::I(s0i));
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_none() { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 20; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s0a)?.r();
l6a = s0a.take();
pc = 25; continue 'run;
}
20 => {
s0a = rt.get_static("com/typesafe/config/impl/OriginType", "GENERIC", "Lcom/typesafe/config/impl/OriginType;")?.r();
l6a = s0a.take();
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s0a)?.r();
l7a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s0a)?.r();
l8a = s0a.take();
s0a = l7a.clone();
s1a = Some(rt.intern("merge of "));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l7a.clone();
s1a = Some(rt.intern("merge of "));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l7a = s0a.take();
pc = 59; continue 'run;
}
59 => {
s0a = l8a.clone();
s1a = Some(rt.intern("merge of "));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 81; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l8a.clone();
s1a = Some(rt.intern("merge of "));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l8a = s0a.take();
pc = 81; continue 'run;
}
81 => {
s0a = l7a.clone();
s1a = l8a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 152; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l7a.clone();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
if s0i >= 0 { pc = 109; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l1a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
l3i = s0i;
pc = 136; continue 'run;
}
109 => {
s0a = l1a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
if s0i >= 0 { pc = 124; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
l3i = s0i;
pc = 136; continue 'run;
}
124 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l3i = s0i;
pc = 136; continue 'run;
}
136 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s1a)?.i();
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l4i = s0i;
pc = 244; continue 'run;
}
152 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
s0a = l9a.clone();
s1a = Some(rt.intern("merge of "));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 186; continue 'run; }
pc = 174; continue 'run;
}
174 => {
s0a = l9a.clone();
s1a = Some(rt.intern("merge of "));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l9a = s0a.take();
pc = 186; continue 'run;
}
186 => {
s0a = l10a.clone();
s1a = Some(rt.intern("merge of "));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 208; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s0a = l10a.clone();
s1a = Some(rt.intern("merge of "));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l10a = s0a.take();
pc = 208; continue 'run;
}
208 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("merge of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(","));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l10a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = -1i32;
l3i = s0i;
s0i = -1i32;
l4i = s0i;
pc = 244; continue 'run;
}
244 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 267; continue 'run; }
pc = 258; continue 'run;
}
258 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
l9a = s0a.take();
pc = 270; continue 'run;
}
267 => {
s0a = None;
l9a = s0a.take();
pc = 270; continue 'run;
}
270 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 293; continue 'run; }
pc = 284; continue 'run;
}
284 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
l10a = s0a.take();
pc = 296; continue 'run;
}
293 => {
s0a = None;
l10a = s0a.take();
pc = 296; continue 'run;
}
296 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 319; continue 'run; }
pc = 310; continue 'run;
}
310 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
l5a = s0a.take();
pc = 366; continue 'run;
}
319 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_none() { pc = 347; continue 'run; }
pc = 335; continue 'run;
}
335 => {
s0a = l5a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 347; continue 'run;
}
347 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_none() { pc = 366; continue 'run; }
pc = 354; continue 'run;
}
354 => {
s0a = l5a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 366; continue 'run;
}
366 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
s5a = l6a.clone();
s6a = l9a.clone();
s7a = l10a.clone();
s8a = l5a.clone();
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 16; continue 'run; }
pc = 13; continue 'run;
}
13 => {
l2i = l2i.wrapping_add(1i32);
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 95; continue 'run; }
pc = 30; continue 'run;
}
30 => {
l2i = l2i.wrapping_add(1i32);
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 47; continue 'run; }
pc = 44; continue 'run;
}
44 => {
l2i = l2i.wrapping_add(1i32);
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s1a)?.i();
if s0i != s1i { pc = 61; continue 'run; }
pc = 58; continue 'run;
}
58 => {
l2i = l2i.wrapping_add(1i32);
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 75; continue 'run;
}
75 => {
l2i = l2i.wrapping_add(1i32);
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 95; continue 'run; }
pc = 92; continue 'run;
}
92 => {
l2i = l2i.wrapping_add(1i32);
pc = 95; continue 'run;
}
95 => {
s0i = l2i;
return Ok(Value::I(s0i));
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m21, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s1a = l1a.clone();
s2a = l2a.clone();
s1i = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m21, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i < s1i { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 21; continue 'run;
}
54 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m25, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("can't merge empty list of origins"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
19 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 44; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigOrigin")?;
return Ok(Value::R(s0a.clone()));
}
44 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i != s1i { pc = 83; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
83 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 104; continue 'run;
}
104 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigOrigin")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 104; continue 'run;
}
137 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i <= s1i { pc = 268; continue 'run; }
pc = 147; continue 'run;
}
147 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
l4a = s0a.take();
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l4a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 137; continue 'run;
}
268 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m25, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/EnumMap")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("com/typesafe/config/impl/SerializedConfigValue$SerializedField"));
rt.invoke(Call::Special, "java/util/EnumMap", "<init>", "(Ljava/lang/Class;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_DESCRIPTION", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "description", "Ljava/lang/String;", &s2a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s0a)?.i();
if s0i < 0 { pc = 48; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "lineNumber", "I", &s2a)?.i();
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s0a)?.i();
if s0i < 0 { pc = 72; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "endLineNumber", "I", &s2a)?.i();
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 72; continue 'run;
}
72 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_TYPE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "originType", "Lcom/typesafe/config/impl/OriginType;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/OriginType", "ordinal", "()I", &[Value::R(s2a.clone())])?.i();
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 113; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "urlOrNull", "Ljava/lang/String;", &s2a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 134; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "resourceOrNull", "Ljava/lang/String;", &s2a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 134; continue 'run;
}
134 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s0a)?.r();
if s0a.is_none() { pc = 155; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigOrigin", "commentsOrNull", "Ljava/util/List;", &s2a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 155; continue 'run;
}
155 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 12; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "toFields", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
12 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "toFields", "()Ljava/util/Map;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m28, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/EnumMap")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/util/EnumMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 380; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 97; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s2a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 97; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l2a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 377; continue 'run;
}
97 => {
s0a = l2a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 377; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0a = rt.get_static("com/typesafe/config/impl/SimpleConfigOrigin$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I")?.r();
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 196, 2i32 => 223, 3i32 => 240, 4i32 => 257, 5i32 => 267, 6i32 => 282, 7i32 => 297, 8i32 => 312, 9i32 => 312, 10i32 => 312, 11i32 => 349, 12i32 => 349, 13i32 => 349, 14i32 => 349, 15i32 => 349, 16i32 => 349, _ => 377 }; continue 'run;
}
196 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("origin missing description field? "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
223 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2i = -1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 377; continue 'run;
}
240 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2i = -1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 377; continue 'run;
}
257 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should always be an ORIGIN_TYPE field"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
267 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 377; continue 'run;
}
282 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 377; continue 'run;
}
297 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 377; continue 'run;
}
312 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("computing delta, base object should not contain "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
349 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("should not appear here: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
377 => {
pc = 21; continue 'run;
}
380 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_DESCRIPTION", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_TYPE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 79; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Missing ORIGIN_TYPE field"));
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
79 => {
s0a = rt.init("com/typesafe/config/impl/OriginType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c106::m0, &[]))?.r();
s1a = l4a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Number", "byteValue", "()B", &[Value::R(s1a.clone())])?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l6a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l7a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l8a = s0a.take();
s0a = l5a.clone();
s1a = rt.get_static("com/typesafe/config/impl/OriginType", "RESOURCE", "Lcom/typesafe/config/impl/OriginType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 148; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = l7a.clone();
if s0a.is_some() { pc = 148; continue 'run; }
pc = 145; continue 'run;
}
145 => {
s0a = l1a.clone();
l7a = s0a.take();
pc = 148; continue 'run;
}
148 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
if s3a.is_none() { pc = 164; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s3a.clone())])?.i();
pc = 165; continue 'run;
}
164 => {
s3i = -1i32;
pc = 165; continue 'run;
}
165 => {
s4a = l3a.clone();
if s4a.is_none() { pc = 176; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s4a = l3a.clone();
s4i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s4a.clone())])?.i();
pc = 177; continue 'run;
}
176 => {
s4i = -1i32;
pc = 177; continue 'run;
}
177 => {
s5a = l5a.clone();
s6a = l6a.clone();
s7a = l7a.clone();
s8a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/EnumMap")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/util/EnumMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 399; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 64; continue 'run;
}
64 => {
pc = 396; continue 'run;
}
67 => {
s0a = rt.get_static("com/typesafe/config/impl/SimpleConfigOrigin$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I")?.r();
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 156, 2i32 => 348, 3i32 => 348, 4i32 => 348, 5i32 => 176, 6i32 => 221, 7i32 => 266, 8i32 => 311, 9i32 => 311, 10i32 => 311, 11i32 => 368, 12i32 => 368, 13i32 => 368, 14i32 => 368, 15i32 => 368, 16i32 => 368, _ => 396 }; continue 'run;
}
156 => {
s0a = l2a.clone();
s1a = l5a.clone();
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 396; continue 'run;
}
176 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 201; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 396; continue 'run;
}
201 => {
s0a = l2a.clone();
s1a = l5a.clone();
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 396; continue 'run;
}
221 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 246; continue 'run; }
pc = 233; continue 'run;
}
233 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 396; continue 'run;
}
246 => {
s0a = l2a.clone();
s1a = l5a.clone();
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 396; continue 'run;
}
266 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 291; continue 'run; }
pc = 278; continue 'run;
}
278 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 396; continue 'run;
}
291 => {
s0a = l2a.clone();
s1a = l5a.clone();
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 396; continue 'run;
}
311 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("applying fields, base object should not contain "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
348 => {
s0a = l2a.clone();
s1a = l5a.clone();
s2a = l0a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 396; continue 'run;
}
368 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("should not appear here: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
396 => {
pc = 21; continue 'run;
}
399 => {
s0a = l2a.clone();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 12; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "toFields", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
12 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m30, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m29, &[Value::R(s0a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfigOrigin",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigOrigin"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;IILcom/typesafe/config/impl/OriginType;Ljava/lang/String;Ljava/lang/String;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/lang/String;IILcom/typesafe/config/impl/OriginType;Ljava/lang/String;Ljava/lang/String;Ljava/util/List<Ljava/lang/String;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "newSimple", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newFile", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newURL", descriptor: "(Ljava/net/URL;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newResource", descriptor: "(Ljava/lang/String;Ljava/net/URL;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newResource", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLineNumber", descriptor: "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addURL", descriptor: "(Ljava/net/URL;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withComments", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<Ljava/lang/String;>;)Lcom/typesafe/config/impl/SimpleConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "prependComments", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/List<Ljava/lang/String;>;)Lcom/typesafe/config/impl/SimpleConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendComments", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/List<Ljava/lang/String;>;)Lcom/typesafe/config/impl/SimpleConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "description", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "filename", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "url", descriptor: "()Ljava/net/URL;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resource", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lineNumber", descriptor: "()I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comments", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeTwo", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigOrigin;Lcom/typesafe/config/impl/SimpleConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "similarity", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigOrigin;Lcom/typesafe/config/impl/SimpleConfigOrigin;)I", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeThree", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigOrigin;Lcom/typesafe/config/impl/SimpleConfigOrigin;Lcom/typesafe/config/impl/SimpleConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeOrigins", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeOrigins", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<+Lcom/typesafe/config/impl/AbstractConfigValue;>;)Lcom/typesafe/config/ConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeOrigins", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<+Lcom/typesafe/config/ConfigOrigin;>;)Lcom/typesafe/config/ConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "toFields", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toFieldsDelta", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigOrigin;)Ljava/util/Map;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/impl/SimpleConfigOrigin;)Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fieldsDelta", descriptor: "(Ljava/util/Map;Ljava/util/Map;)Ljava/util/Map;", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;)Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromFields", descriptor: "(Ljava/util/Map;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;)Lcom/typesafe/config/impl/SimpleConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "applyFieldsDelta", descriptor: "(Ljava/util/Map;Ljava/util/Map;)Ljava/util/Map;", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;)Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromBase", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigOrigin;Ljava/util/Map;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/typesafe/config/impl/SimpleConfigOrigin;Ljava/util/Map<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;>;)Lcom/typesafe/config/impl/SimpleConfigOrigin;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLineNumber", descriptor: "(I)Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withComments", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "description", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "lineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "endLineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "originType", descriptor: "Lcom/typesafe/config/impl/OriginType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "urlOrNull", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "resourceOrNull", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "commentsOrNull", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "MERGE_OF_PREFIX", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("merge of ")), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
