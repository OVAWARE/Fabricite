#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "guessSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 22; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
l2a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m14, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "appendIncluder", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getIncluder", "()Lcom/typesafe/config/ConfigIncluder;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m12, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setIncluder", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.enter(crate::m0_com_typesafe_config::c119::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/Parseable", "initialOptions", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("com/typesafe/config/impl/SimpleIncludeContext")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c155::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/typesafe/config/impl/Parseable", "includeContext", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable", "initialOptions", "Lcom/typesafe/config/ConfigParseOptions;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getOriginDescription", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 48; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable", "initialOptions", "Lcom/typesafe/config/ConfigParseOptions;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getOriginDescription", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/typesafe/config/impl/Parseable", "initialOrigin", &s0a, Value::R(s1a.clone()))?;
pc = 56; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "createOrigin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/Parseable", "initialOrigin", &s0a, Value::R(s1a.clone()))?;
pc = 56; continue 'run;
}
56 => {
return Ok(Value::Void);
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "reader", "()Ljava/io/Reader;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 10; continue 'run;
}
10 => {
return Ok(Value::Void);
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
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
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
l2a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("/"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 17; continue 'run;
}
17 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable", "includeContext", "Lcom/typesafe/config/ConfigIncludeContext;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern(""));
s4a = Some(rt.intern("object at file root"));
s5a = l0a.clone();
s5a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "name", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/Parseable", "parseStack", "Ljava/lang/ThreadLocal;")?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/LinkedList")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 50i32;
if s0i < s1i { pc = 50; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$Parse")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Parseable", "initialOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s2a)?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("include statements nested more than 50 times, you probably have a cycle in your includes. Trace: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c11::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = l2a.clone();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "java/util/LinkedList", "addFirst", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parseValue", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m10, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/LinkedList", "removeFirst", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = rt.get_static("com/typesafe/config/impl/Parseable", "parseStack", "Ljava/lang/ThreadLocal;")?.r();
rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 82; continue 'run;
}
82 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
84 => {
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/LinkedList", "removeFirst", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = rt.get_static("com/typesafe/config/impl/Parseable", "parseStack", "Ljava/lang/ThreadLocal;")?.r();
rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 104; continue 'run;
}
104 => {
s0a = l4a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 84; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = rt.enter(crate::m0_com_typesafe_config::c119::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getOriginDescription", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getOriginDescription", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
pc = 29; continue 'run;
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable", "initialOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
l3a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c119::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "rawParseValue", "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
7 => {
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getAllowMissing", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/io/IOException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(". Allowing Missing File, this can be turned off by setting ConfigParseOptions.allowMissing = false"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m39, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("exception loading "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(": "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(": "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/io/IOException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("com/typesafe/config/ConfigException$IO")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = l3a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern(": "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l3a.clone();
s4a = rt.invoke(Call::Virtual, "java/io/IOException", "getMessage", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c7::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 7; continue 'run; } return Err(thrown); }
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
let mut l7a: Ref = None;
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
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "reader", "(Lcom/typesafe/config/ConfigParseOptions;)Ljava/io/Reader;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "contentType", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 76; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 65; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Overriding syntax "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" with Content-Type which specified "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
pc = 65; continue 'run;
}
65 => {
s0a = l2a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setSyntax", "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 79; continue 'run;
}
76 => {
s0a = l2a.clone();
l5a = s0a.take();
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l1a.clone();
s3a = l5a.clone();
s0a = match rt.enter(crate::m0_com_typesafe_config::c119::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l3a.clone();
rt.invoke(Call::Virtual, "java/io/Reader", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
96 => {
l7a = s0a.take();
s0a = l3a.clone();
rt.invoke(Call::Virtual, "java/io/Reader", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l7a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 96; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "PROPERTIES", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigDocumentParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c59::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "includeContext", "()Lcom/typesafe/config/ConfigIncludeContext;", &[Value::R(s3a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c93::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parseValue", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m10, &[Value::R(s0a.clone())]))?.r();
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
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parseValue", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable", "initialOptions", "Lcom/typesafe/config/ConfigParseOptions;", &s0a)?.r();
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
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("UTF-8"));
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m28, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("java/io/InputStreamReader") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
match rt.invoke(Call::Special, "java/io/InputStreamReader", "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = match rt.new_object("java/io/BufferedReader") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l2a.clone();
match rt.invoke(Call::Special, "java/io/BufferedReader", "<init>", "(Ljava/io/Reader;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
19 => {
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Java runtime does not support UTF-8"));
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/UnsupportedEncodingException") { s0a = Some(thrown.0); pc = 19; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c108::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/io/File", "isAbsolute", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "java/net/URL", "toURI", "()Ljava/net/URI;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = match rt.new_object("java/net/URI") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
match rt.invoke(Call::Special, "java/net/URI", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "java/net/URI", "resolve", "(Ljava/net/URI;)Ljava/net/URI;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/net/URI", "toURL", "()Ljava/net/URL;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
43 => {
l2a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
46 => {
l2a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
49 => {
l2a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/MalformedURLException") { s0a = Some(thrown.0); pc = 43; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/net/URISyntaxException") { s0a = Some(thrown.0); pc = 46; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 49; continue 'run; } return Err(thrown); }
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
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/File", "isAbsolute", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/File", "getParentFile", "()Ljava/io/File;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l1a.clone();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/io/File;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableNotFound")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c111::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableReader")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m29, &[Value::R(s2a.clone())]))?.r();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c113::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableString")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c116::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s0a = rt.invoke(Call::Virtual, "java/net/URL", "getProtocol", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("file"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m8, &[Value::R(s0a.clone())]))?.r();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableURL")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c117::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableFile")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c110::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableResourceURL")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
s5a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c114::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getClassLoader", "()Ljava/lang/ClassLoader;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("null class loader; pass in a class loader or use Thread.currentThread().setContextClassLoader()"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$ParseableResources")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c115::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m27, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m37, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Parseable$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c107::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/typesafe/config/impl/Parseable", "parseStack", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Parseable",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigParseable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fixupOptions", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "postConstruct", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "()Ljava/io/Reader;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Ljava/io/Reader;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trace", descriptor: "(Ljava/lang/String;)V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "guessSyntax", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentType", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseable;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "includeContext", descriptor: "()Lcom/typesafe/config/ConfigIncludeContext;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forceParsedToObject", descriptor: "(Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x12, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseDocument", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/parser/ConfigDocument;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseDocument", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/parser/ConfigDocument;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x12, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseValue", descriptor: "(Ljava/io/Reader;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseDocument", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/parser/ConfigDocument;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawParseDocument", descriptor: "(Ljava/io/Reader;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/parser/ConfigDocument;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "()Lcom/typesafe/config/ConfigObject;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseConfigDocument", descriptor: "()Lcom/typesafe/config/parser/ConfigDocument;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createOrigin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "options", descriptor: "()Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerFromStream", descriptor: "(Ljava/io/InputStream;)Ljava/io/Reader;", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerFromStream", descriptor: "(Ljava/io/InputStream;Ljava/lang/String;)Ljava/io/Reader;", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doNotClose", descriptor: "(Ljava/io/Reader;)Ljava/io/Reader;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/net/URL;Ljava/lang/String;)Ljava/net/URL;", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/io/File;Ljava/lang/String;)Ljava/io/File;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNotFound", descriptor: "(Ljava/lang/String;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newReader", descriptor: "(Ljava/io/Reader;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newString", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newURL", descriptor: "(Ljava/net/URL;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newFile", descriptor: "(Ljava/io/File;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newResourceURL", descriptor: "(Ljava/net/URL;Lcom/typesafe/config/ConfigParseOptions;Ljava/lang/String;Lcom/typesafe/config/impl/Parseable$Relativizer;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newResources", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;"), annotations: &[] }, default: None },
        MethodInfo { name: "convertResourceName", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "newResources", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newProperties", descriptor: "(Ljava/util/Properties;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/io/InputStream;)Ljava/io/Reader;", is_static: true, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Ljava/net/URL;Lcom/typesafe/config/ConfigParseOptions;Ljava/lang/String;Lcom/typesafe/config/impl/Parseable$Relativizer;)Lcom/typesafe/config/impl/Parseable;", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "includeContext", descriptor: "Lcom/typesafe/config/ConfigIncludeContext;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "initialOptions", descriptor: "Lcom/typesafe/config/ConfigParseOptions;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "initialOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "parseStack", descriptor: "Ljava/lang/ThreadLocal;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/lang/ThreadLocal<Ljava/util/LinkedList<Lcom/typesafe/config/impl/Parseable;>;>;"), annotations: &[] } }, FieldInfo { name: "MAX_INCLUDE_DEPTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(50)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "jsonContentType", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("application/json")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "propertiesContentType", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("text/x-java-properties")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "hoconContentType", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("application/hocon")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
