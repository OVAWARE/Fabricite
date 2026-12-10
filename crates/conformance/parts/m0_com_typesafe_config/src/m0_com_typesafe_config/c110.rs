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
rt.put_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableFile", "postConstruct", "(Lcom/typesafe/config/ConfigParseOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m31, &[]))?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Loading config from a file: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
pc = 31; continue 'run;
}
31 => {
s0a = rt.new_object("java/io/FileInputStream")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s2a)?.r();
rt.invoke(Call::Special, "java/io/FileInputStream", "<init>", "(Ljava/io/File;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m42, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/io/File", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m17, &[Value::R(s0a.clone())]))?.r();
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
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/io/File", "isAbsolute", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/io/File")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
pc = 35; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m31, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
pc = 35; continue 'run;
}
35 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
41 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/File", "exists", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 83; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" exists, so loading it as a file"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable$ParseableFile", "options", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setOriginDescription", "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
83 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" does not exist, so trying it as a classpath resource"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m5, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c119::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/io/File", "getPath", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m2, &[Value::R(s0a.clone())]))?.r();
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
s1a = rt.get_field("com/typesafe/config/impl/Parseable$ParseableFile", "input", "Ljava/io/File;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/io/File", "getPath", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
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
    name: "com/typesafe/config/impl/Parseable$ParseableFile",
    super_name: "com/typesafe/config/impl/Parseable",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/io/File;Lcom/typesafe/config/ConfigParseOptions;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reader", descriptor: "()Ljava/io/Reader;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "guessSyntax", descriptor: "()Lcom/typesafe/config/ConfigSyntax;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativeTo", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigParseable;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createOrigin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "input", descriptor: "Ljava/io/File;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
