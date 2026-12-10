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
rt.enter(crate::m0_com_typesafe_config::c119::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", &s0a, Value::R(s1a.clone()))?;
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
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c117::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableURL", "postConstruct", "(Lcom/typesafe/config/ConfigParseOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = Some(rt.intern("reader() without options should not be called on ParseableURL"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = rt.get_static("com/typesafe/config/impl/Parseable$3", "$SwitchMap$com$typesafe$config$ConfigSyntax", "[I")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigSyntax", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 48, 2i32 => 51, 3i32 => 54, _ => 57 }; continue 'run;
}
48 => {
s0a = Some(rt.intern("application/json"));
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = Some(rt.intern("application/hocon"));
return Ok(Value::R(s0a.clone()));
}
54 => {
s0a = Some(rt.intern("text/x-java-properties"));
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0i = match rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = Some(rt.intern("Loading config from a URL: "));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/net/URL", "openConnection", "()Ljava/net/URLConnection;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = match rt.init("com/typesafe/config/impl/Parseable$ParseableURL").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c117::m3, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 58; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l2a.clone();
s1a = Some(rt.intern("Accept"));
s2a = l3a.clone();
match rt.invoke(Call::Virtual, "java/net/URLConnection", "setRequestProperty", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 58; continue 'run;
}
58 => {
s0a = l2a.clone();
match rt.invoke(Call::Virtual, "java/net/URLConnection", "connect", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s1a = l2a.clone();
s1a = match rt.invoke(Call::Virtual, "java/net/URLConnection", "getContentType", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_none() { pc = 154; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = match rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = Some(rt.intern("URL sets Content-Type: '"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(rt.intern("'"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 59i32;
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l4i = s0i;
s0i = l4i;
if s0i < 0 { pc = 154; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = match rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = 0i32;
s3i = l4i;
s1a = match rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 154; continue 'run;
}
154 => {
s0a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/net/URLConnection", "getInputStream", "()Ljava/io/InputStream;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = match rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m42, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
166 => {
l2a = s0a.take();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
169 => {
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Cannot load config from URL: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s3a)?.r();
s3a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/FileNotFoundException") { s0a = Some(thrown.0); pc = 166; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 169; continue 'run; } return Err(thrown); }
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/net/URL", "getPath", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m17, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 93; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a)?.r();
s1a = Some(rt.intern("application/json"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a)?.r();
s1a = Some(rt.intern("text/x-java-properties"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "PROPERTIES", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s0a)?.r();
s1a = Some(rt.intern("application/hocon"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("'"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "contentType", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' isn't a known content type"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
pc = 91; continue 'run;
}
91 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
93 => {
s0a = None;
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m30, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 15; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableURL", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableURL", "input", "Ljava/net/URL;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/net/URL", "toExternalForm", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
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

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Parseable$ParseableURL",
    super_name: "com/typesafe/config/impl/Parseable",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/net/URL;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/net/URL;Lcom/typesafe/config/ConfigParseOptions;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "()Ljava/io/Reader;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "acceptContentType", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Ljava/lang/String;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Ljava/io/Reader;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "guessSyntax", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentType", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseable;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createOrigin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "input", descriptor: "Ljava/net/URL;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: None, annotations: &[] } }, FieldInfo { name: "contentType", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
