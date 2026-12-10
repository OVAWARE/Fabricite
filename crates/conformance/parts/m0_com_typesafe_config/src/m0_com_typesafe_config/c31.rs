#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/ConfigParseOptions", "syntax", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/ConfigParseOptions", "originDescription", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/typesafe/config/ConfigParseOptions", "allowMissing", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/typesafe/config/ConfigParseOptions", "includer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/typesafe/config/ConfigParseOptions", "classLoader", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigParseOptions")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
s4i = 1i32;
s5a = None;
s6a = None;
rt.enter(crate::m0_com_typesafe_config::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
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
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "syntax", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigParseOptions")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/typesafe/config/ConfigParseOptions", "allowMissing", "Z", &s4a)?.i();
s5a = l0a.clone();
s5a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s5a)?.r();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s6a)?.r();
rt.enter(crate::m0_com_typesafe_config::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "syntax", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = rt.new_object("com/typesafe/config/ConfigParseOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/ConfigParseOptions", "syntax", "Lcom/typesafe/config/ConfigSyntax;", &s2a)?.r();
s3a = l1a.clone();
s4a = l0a.clone();
s4i = rt.get_field("com/typesafe/config/ConfigParseOptions", "allowMissing", "Z", &s4a)?.i();
s5a = l0a.clone();
s5a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s5a)?.r();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s6a)?.r();
rt.enter(crate::m0_com_typesafe_config::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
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
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/ConfigParseOptions", "allowMissing", "Z", &s0a)?.i();
s1i = l1i;
if s0i != s1i { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigParseOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/ConfigParseOptions", "syntax", "Lcom/typesafe/config/ConfigSyntax;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s3a)?.r();
s4i = l1i;
s5a = l0a.clone();
s5a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s5a)?.r();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s6a)?.r();
rt.enter(crate::m0_com_typesafe_config::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/ConfigParseOptions", "allowMissing", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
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
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigParseOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/ConfigParseOptions", "syntax", "Lcom/typesafe/config/ConfigSyntax;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/ConfigParseOptions", "originDescription", "Ljava/lang/String;", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/typesafe/config/ConfigParseOptions", "allowMissing", "Z", &s4a)?.i();
s5a = l1a.clone();
s6a = l0a.clone();
s6a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s6a)?.r();
rt.enter(crate::m0_com_typesafe_config::c31::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("null includer passed to appendIncluder"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
if s0a.is_none() { pc = 46; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncluder", "withFallback", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigIncluder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setIncluder", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
46 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setIncluder", "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "includer", "Lcom/typesafe/config/ConfigIncluder;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s0a)?.r();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.invoke(Call::Static, "java/lang/Thread", "currentThread", "()Ljava/lang/Thread;", &[])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Thread", "getContextClassLoader", "()Ljava/lang/ClassLoader;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/ConfigParseOptions", "classLoader", "Ljava/lang/ClassLoader;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigParseOptions",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigSyntax;Ljava/lang/String;ZLcom/typesafe/config/ConfigIncluder;Ljava/lang/ClassLoader;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaults", descriptor: "()Lcom/typesafe/config/ConfigParseOptions;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setSyntax", descriptor: "(Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setSyntaxFromFilename", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSyntax", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setOriginDescription", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOriginDescription", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallbackOriginDescription", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAllowMissing", descriptor: "(Z)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAllowMissing", descriptor: "()Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setIncluder", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prependIncluder", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendIncluder", descriptor: "(Lcom/typesafe/config/ConfigIncluder;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIncluder", descriptor: "()Lcom/typesafe/config/ConfigIncluder;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setClassLoader", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/ConfigParseOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getClassLoader", descriptor: "()Ljava/lang/ClassLoader;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "syntax", descriptor: "Lcom/typesafe/config/ConfigSyntax;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "originDescription", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "allowMissing", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "includer", descriptor: "Lcom/typesafe/config/ConfigIncluder;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "classLoader", descriptor: "Ljava/lang/ClassLoader;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
