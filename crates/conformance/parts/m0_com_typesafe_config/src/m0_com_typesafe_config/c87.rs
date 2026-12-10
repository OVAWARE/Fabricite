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
rt.enter(crate::m0_com_typesafe_config::c45::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Unquoted")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s3a)?.r();
s3a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s3a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c96::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 117; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m16, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s0a)?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m17, &[Value::R(s0a.clone())]))?.i();
l3i = s0i;
s0a = rt.new_object("com/typesafe/config/impl/ConfigReference")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigNodeSimpleValue", "token", "Lcom/typesafe/config/impl/Token;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("com/typesafe/config/impl/SubstitutionExpression")?;
s4a = s3a.clone(); 
s5a = l2a.clone();
s6i = l3i;
rt.enter(crate::m0_com_typesafe_config::c160::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i)])?;
rt.enter(crate::m0_com_typesafe_config::c94::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
117 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ConfigNodeSimpleValue did not contain a valid value token"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNodeSimpleValue",
    super_name: "com/typesafe/config/impl/AbstractConfigNodeValue",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/Token;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tokens", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "token", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "token", descriptor: "Lcom/typesafe/config/impl/Token;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
