#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m33, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parse", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/typesafe/config/ConfigParseOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c31::m1, &[]))?.r();
s0a = rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c18::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parse", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/typesafe/config/impl/Parseable").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c119::m34, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Parseable", "parse", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/typesafe/config/ConfigParseOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c31::m1, &[]))?.r();
s0a = rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c18::m58, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigFactory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedContextClassLoader", descriptor: "(Ljava/lang/String;)Ljava/lang/ClassLoader;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureClassLoader", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;Ljava/lang/String;)Lcom/typesafe/config/ConfigParseOptions;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lcom/typesafe/config/Config;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Lcom/typesafe/config/Config;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Lcom/typesafe/config/Config;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/lang/ClassLoader;Lcom/typesafe/config/ConfigParseOptions;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;Lcom/typesafe/config/ConfigResolveOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReference", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReference", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReferenceUnresolved", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReferenceUnresolved", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultOverrides", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultOverrides", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultApplication", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultApplication", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultApplication", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invalidateCaches", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "systemProperties", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "systemEnvironmentOverrides", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "systemEnvironment", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseProperties", descriptor: "(Ljava/util/Properties;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseProperties", descriptor: "(Ljava/util/Properties;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseReader", descriptor: "(Ljava/io/Reader;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseReader", descriptor: "(Ljava/io/Reader;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseURL", descriptor: "(Ljava/net/URL;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseURL", descriptor: "(Ljava/net/URL;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseFile", descriptor: "(Ljava/io/File;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseFile", descriptor: "(Ljava/io/File;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseFileAnySyntax", descriptor: "(Ljava/io/File;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseFileAnySyntax", descriptor: "(Ljava/io/File;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResources", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseApplicationReplacement", descriptor: "()Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Ljava/util/Optional<Lcom/typesafe/config/Config;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseApplicationReplacement", descriptor: "(Ljava/lang/ClassLoader;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/ClassLoader;)Ljava/util/Optional<Lcom/typesafe/config/Config;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseApplicationReplacement", descriptor: "(Lcom/typesafe/config/ConfigParseOptions;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/typesafe/config/ConfigParseOptions;)Ljava/util/Optional<Lcom/typesafe/config/Config;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseString", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseString", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseMap", descriptor: "(Ljava/util/Map;Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/String;+Ljava/lang/Object;>;Ljava/lang/String;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseMap", descriptor: "(Ljava/util/Map;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/String;+Ljava/lang/Object;>;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "getConfigLoadingStrategy", descriptor: "()Lcom/typesafe/config/ConfigLoadingStrategy;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOverrideWithEnv", descriptor: "()Ljava/lang/Boolean;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "STRATEGY_PROPERTY_NAME", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("config.strategy")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "OVERRIDE_WITH_ENV_PROPERTY_NAME", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("config.override_with_env_vars")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
