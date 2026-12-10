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
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "$VALUES", "[Lcom/typesafe/config/impl/ResolveStatus;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/impl/ResolveStatus;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/impl/ResolveStatus;")?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 40; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
return Ok(Value::R(s0a.clone()));
}
40 => {
pc = 7; continue 'run;
}
43 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i == 0 { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
pc = 13; continue 'run;
}
10 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
pc = 13; continue 'run;
}
13 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveStatus")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UNRESOLVED"));
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c134::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/ResolveStatus")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("RESOLVED"));
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c134::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", Value::R(s0a.clone()))?;
s0i = 2i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/ResolveStatus", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/impl/ResolveStatus", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ResolveStatus",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "fromValues", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x18, signature: Some("(Ljava/util/Collection<+Lcom/typesafe/config/impl/AbstractConfigValue;>;)Lcom/typesafe/config/impl/ResolveStatus;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromBoolean", descriptor: "(Z)Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x18, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNRESOLVED", descriptor: "Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "RESOLVED", descriptor: "Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/impl/ResolveStatus;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/impl/ResolveStatus;>;"), annotations: &[] },
    record: &[],
};
