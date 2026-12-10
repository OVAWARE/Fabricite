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
rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.get_field("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "comment", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.get_static("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "COMMENT_UPDATER", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "getAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "COMMENT_UPDATER", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s1a = l0a.clone();
s2a = None;
s3a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary", "comment", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "comment", "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/AbstractCommentedConfigurationNode"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractCommentedConfigurationNode")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "comment", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "comment", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m46, &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = 31i32;
s1i = l1i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "comment", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Static, "java/util/Objects", "hashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0i = l1i;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractCommentedConfigurationNode", "from", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("org/spongepowered/configurate/AbstractCommentedConfigurationNode"));
s1a = Some(Obj::class("java/lang/String"));
s2a = Some(rt.intern("comment"));
s0a = rt.invoke(Call::Static, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "newUpdater", "(Ljava/lang/Class;Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/AbstractCommentedConfigurationNode", "COMMENT_UPDATER", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/AbstractCommentedConfigurationNode",
    super_name: "org/spongepowered/configurate/AbstractConfigurationNode",
    interfaces: &["org/spongepowered/configurate/CommentedConfigurationNodeIntermediary"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/AbstractCommentedConfigurationNode;Lorg/spongepowered/configurate/AbstractCommentedConfigurationNode;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(TA;TA;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractCommentedConfigurationNode;Lorg/spongepowered/configurate/ConfigurationOptions;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/lang/Object;TA;Lorg/spongepowered/configurate/ConfigurationOptions;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "comment", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comment", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "commentIfAbsent", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "COMMENT_UPDATER", descriptor: "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", is_static: true, constant: None, meta: Meta { access: 0x1c, signature: Some("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater<Lorg/spongepowered/configurate/AbstractCommentedConfigurationNode;Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "comment", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x44, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<N::Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary<TN;>;A:Lorg/spongepowered/configurate/AbstractCommentedConfigurationNode<TN;TA;>;>Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TA;>;Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary<TN;>;"), annotations: &[] },
    record: &[],
};
