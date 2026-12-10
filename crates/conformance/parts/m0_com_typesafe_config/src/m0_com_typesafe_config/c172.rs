#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/TokenType", "PROBLEM", "Lcom/typesafe/config/impl/TokenType;")?.r();
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c161::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/Tokens$Problem", "what", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/typesafe/config/impl/Tokens$Problem", "message", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/typesafe/config/impl/Tokens$Problem", "suggestQuotes", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/typesafe/config/impl/Tokens$Problem", "cause", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1i = 39i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "what", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1i = 39i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern(" ("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "message", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Tokens$Problem"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c161::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 77; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Tokens$Problem")?;
s0a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "what", "Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "what", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 77; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Tokens$Problem")?;
s0a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "message", "Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "message", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 77; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Tokens$Problem")?;
s0i = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "suggestQuotes", "Z", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "suggestQuotes", "Z", &s1a)?.i();
if s0i != s1i { pc = 77; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Tokens$Problem")?;
s0a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "cause", "Ljava/lang/Throwable;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "cause", "Ljava/lang/Throwable;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 77; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0i = 1i32;
pc = 78; continue 'run;
}
77 => {
s0i = 0i32;
pc = 78; continue 'run;
}
78 => {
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 41i32;
s1i = 41i32;
s2a = l0a.clone();
s2i = rt.enter(crate::m0_com_typesafe_config::c161::m11, &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "what", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "message", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "suggestQuotes", "Z", &s2a)?.i();
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/Boolean", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "cause", "Ljava/lang/Throwable;", &s0a)?.r();
if s0a.is_none() { pc = 73; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Tokens$Problem", "cause", "Ljava/lang/Throwable;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
pc = 73; continue 'run;
}
73 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Tokens$Problem",
    super_name: "com/typesafe/config/impl/Token",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Ljava/lang/String;ZLjava/lang/Throwable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "what", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "message", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "suggestQuotes", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cause", descriptor: "()Ljava/lang/Throwable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canEqual", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "what", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "message", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "suggestQuotes", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "cause", descriptor: "Ljava/lang/Throwable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
