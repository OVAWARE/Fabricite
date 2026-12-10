#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "$VALUES", "[Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lorg/spongepowered/configurate/loader/CommentHandlers;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lorg/spongepowered/configurate/loader/CommentHandlers;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/loader/CommentHandlers", "delegate", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers", "delegate", "Lorg/spongepowered/configurate/loader/CommentHandler;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/CommentHandler", "extractHeader", "(Ljava/io/BufferedReader;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers", "delegate", "Lorg/spongepowered/configurate/loader/CommentHandler;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/CommentHandler", "toComment", "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0a = l0a.clone();
s1i = 4096i32;
rt.invoke(Call::Virtual, "java/io/BufferedReader", "mark", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/loader/CommentHandler")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/CommentHandler", "extractHeader", "(Ljava/io/BufferedReader;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 54; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "java/io/BufferedReader", "reset", "()V", &[Value::R(s0a.clone())])?;
pc = 57; continue 'run;
}
54 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
57 => {
pc = 14; continue 'run;
}
60 => {
s0a = None;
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
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/nio/CharBuffer", "allocate", "(I)Ljava/nio/CharBuffer;", &[Value::I(s0i)])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/BufferedReader", "read", "(Ljava/nio/CharBuffer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/CharBuffer", "limit", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
22 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/CharBuffer", "flip", "()Ljava/nio/Buffer;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "contentEquals", "(Ljava/lang/CharSequence;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("HASH"));
s3i = 0i32;
s4a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("#"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c41::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("org/spongepowered/configurate/loader/CommentHandlers", "HASH", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("DOUBLE_SLASH"));
s3i = 1i32;
s4a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("//"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c41::m0, &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("org/spongepowered/configurate/loader/CommentHandlers", "DOUBLE_SLASH", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("SLASH_BLOCK"));
s3i = 2i32;
s4a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("/*"));
s7a = Some(rt.intern("*/"));
s8a = Some(rt.intern("*"));
s9a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c40::m4, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("org/spongepowered/configurate/loader/CommentHandlers", "SLASH_BLOCK", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("XML_STYLE"));
s3i = 3i32;
s4a = rt.new_object("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("<!--"));
s7a = Some(rt.intern("-->"));
s8a = Some(rt.intern("~"));
s9a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c40::m4, &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("org/spongepowered/configurate/loader/CommentHandlers", "XML_STYLE", Value::R(s0a.clone()))?;
s0i = 4i32;
s0a = rt.new_ref_array("org/spongepowered/configurate/loader/CommentHandlers", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "HASH", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "DOUBLE_SLASH", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "SLASH_BLOCK", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "XML_STYLE", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("org/spongepowered/configurate/loader/CommentHandlers", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/CommentHandlers",
    super_name: "java/lang/Enum",
    interfaces: &["org/spongepowered/configurate/loader/CommentHandler"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILorg/spongepowered/configurate/loader/CommentHandler;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lorg/spongepowered/configurate/loader/CommentHandler;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "extractHeader", descriptor: "(Ljava/io/BufferedReader;)Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toComment", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<Ljava/lang/String;>;)Ljava/util/stream/Stream<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "extractComment", descriptor: "(Ljava/io/BufferedReader;Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/io/BufferedReader;Ljava/lang/Iterable<Lorg/spongepowered/configurate/loader/CommentHandler;>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "beginsWithPrefix", descriptor: "(Ljava/lang/String;Ljava/io/BufferedReader;)Z", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "HASH", descriptor: "Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "DOUBLE_SLASH", descriptor: "Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "SLASH_BLOCK", descriptor: "Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "XML_STYLE", descriptor: "Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "READAHEAD_LEN", descriptor: "I", is_static: true, constant: Some(Constant::Int(4096)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "delegate", descriptor: "Lorg/spongepowered/configurate/loader/CommentHandler;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lorg/spongepowered/configurate/loader/CommentHandlers;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/Immutable;"],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lorg/spongepowered/configurate/loader/CommentHandlers;>;Lorg/spongepowered/configurate/loader/CommentHandler;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/Immutable;", values: &[] }] },
    record: &[],
};
