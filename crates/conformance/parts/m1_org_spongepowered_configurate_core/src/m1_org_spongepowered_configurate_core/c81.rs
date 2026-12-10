#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Processor$Factory", "make", "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Processor;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c81::m5, descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Processor;", is_static: true }, vec![]);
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Processor", "process", "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c81::m6, descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: true }, vec![Value::R(s0a.clone())]);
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary"));
if s0i == 0 { pc = 50; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
l3a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Comment", "override", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Comment", "value", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary", "comment", "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 50; continue 'run;
}
37 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Comment", "value", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary", "commentIfAbsent", "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 50; continue 'run;
}
50 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/meta/Processor",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "process", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "comments", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "localizedComments", descriptor: "(Ljava/util/ResourceBundle;)Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/ResourceBundle;)Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$localizedComments$3", descriptor: "(Ljava/util/ResourceBundle;Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Processor;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$localizedComments$2", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/String;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comments$1", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Processor;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comments$0", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Comment;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
