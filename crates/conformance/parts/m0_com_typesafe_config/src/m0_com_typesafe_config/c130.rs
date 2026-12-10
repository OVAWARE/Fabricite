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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/ResolveSource$Node", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ResolveSource$Node", "next", &s0a, Value::R(s1a.clone()))?;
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
s2a = None;
rt.enter(crate::m0_com_typesafe_config::c130::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c130::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
pc = 2; continue 'run;
}
2 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
l1a = s0a.take();
pc = 2; continue 'run;
}
17 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "value", "Ljava/lang/Object;", &s2a)?.r();
rt.enter(crate::m0_com_typesafe_config::c130::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 47; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "prepend", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 26; continue 'run;
}
47 => {
s0a = l1a.clone();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("["));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "reverse", "()Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 58; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "value", "Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_none() { pc = 50; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l1a.clone();
s1a = Some(rt.intern(" <= "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$Node", "next", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 20; continue 'run;
}
58 => {
s0a = l1a.clone();
s1a = Some(rt.intern("]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ResolveSource$Node",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Lcom/typesafe/config/impl/ResolveSource$Node;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TT;Lcom/typesafe/config/impl/ResolveSource$Node<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "prepend", descriptor: "(Ljava/lang/Object;)Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TT;)Lcom/typesafe/config/impl/ResolveSource$Node<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "head", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "tail", descriptor: "()Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/typesafe/config/impl/ResolveSource$Node<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "()Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/typesafe/config/impl/ResolveSource$Node<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("TT;"), annotations: &[] } }, FieldInfo { name: "next", descriptor: "Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/typesafe/config/impl/ResolveSource$Node<TT;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
