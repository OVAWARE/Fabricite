#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("org/spongepowered/configurate/loader/HeaderMode", "PRESERVE", "Lorg/spongepowered/configurate/loader/HeaderMode;")?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "headerMode", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.init("org/spongepowered/configurate/ConfigurationOptions").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c18::m1, &[]))?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "defaultOptions", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "source", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c34::m1, &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "source", "Ljava/util/concurrent/Callable;", &s0a)?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "sink", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c34::m1, &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "sink", "Ljava/util/concurrent/Callable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "headerMode", "Lorg/spongepowered/configurate/loader/HeaderMode;", &s0a)?.r();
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "defaultOptions", "Lorg/spongepowered/configurate/ConfigurationOptions;", &s2a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationOptions")?;
s2a = Some(rt.intern("defaultOptions (updated)"));
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationOptions")?;
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "defaultOptions", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c34::m1, &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "defaultOptions", "Lorg/spongepowered/configurate/ConfigurationOptions;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.make_lambda("java/util/concurrent/Callable", "call", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c34::m18, descriptor: "(Ljava/lang/String;)Ljava/io/BufferedReader;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "source", "(Ljava/util/concurrent/Callable;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "build", "()Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "load", "()Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("output"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.new_object("java/io/StringWriter")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/io/StringWriter", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/concurrent/Callable", "call", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c34::m17, descriptor: "(Ljava/io/StringWriter;)Ljava/io/BufferedWriter;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "sink", "(Ljava/util/concurrent/Callable;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "build", "()Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "save", "(Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/StringWriter", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/BufferedWriter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/io/BufferedWriter", "<init>", "(Ljava/io/Writer;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/BufferedReader")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/StringReader")?;
s3a = s2a.clone(); 
s4a = l0a.clone();
rt.invoke(Call::Special, "java/io/StringReader", "<init>", "(Ljava/lang/String;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.invoke(Call::Special, "java/io/BufferedReader", "<init>", "(Ljava/io/Reader;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "self", descriptor: "()Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "file", descriptor: "(Ljava/io/File;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/io/File;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "(Ljava/nio/file/Path;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/nio/file/Path;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "url", descriptor: "(Ljava/net/URL;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/net/URL;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "source", descriptor: "(Ljava/util/concurrent/Callable;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/concurrent/Callable<Ljava/io/BufferedReader;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "source", descriptor: "()Ljava/util/concurrent/Callable;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/concurrent/Callable<Ljava/io/BufferedReader;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sink", descriptor: "(Ljava/util/concurrent/Callable;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/concurrent/Callable<Ljava/io/BufferedWriter;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "sink", descriptor: "()Ljava/util/concurrent/Callable;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/concurrent/Callable<Ljava/io/BufferedWriter;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headerMode", descriptor: "(Lorg/spongepowered/configurate/loader/HeaderMode;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/loader/HeaderMode;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "headerMode", descriptor: "()Lorg/spongepowered/configurate/loader/HeaderMode;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultOptions", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationOptions;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultOptions", descriptor: "(Ljava/util/function/UnaryOperator;)Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Lorg/spongepowered/configurate/ConfigurationOptions;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultOptions", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TL;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildAndLoadString", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "buildAndSaveString", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/String;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$buildAndSaveString$3", descriptor: "(Ljava/io/StringWriter;)Ljava/io/BufferedWriter;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$buildAndLoadString$2", descriptor: "(Ljava/lang/String;)Ljava/io/BufferedReader;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$url$1", descriptor: "(Ljava/net/URL;)Ljava/io/BufferedReader;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$path$0", descriptor: "(Ljava/nio/file/Path;)Ljava/io/BufferedReader;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "headerMode", descriptor: "Lorg/spongepowered/configurate/loader/HeaderMode;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "source", descriptor: "Ljava/util/concurrent/Callable;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: Some("Ljava/util/concurrent/Callable<Ljava/io/BufferedReader;>;"), annotations: &[] } }, FieldInfo { name: "sink", descriptor: "Ljava/util/concurrent/Callable;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: Some("Ljava/util/concurrent/Callable<Ljava/io/BufferedWriter;>;"), annotations: &[] } }, FieldInfo { name: "defaultOptions", descriptor: "Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder<TT;TL;>;L:Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader<*>;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
