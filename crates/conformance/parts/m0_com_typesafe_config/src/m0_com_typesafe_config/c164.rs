#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "lastTokenWasSimpleValue", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m31, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s0a = rt.enter(crate::m0_com_typesafe_config::c164::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s0a = rt.enter(crate::m0_com_typesafe_config::c164::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "lastTokenWasSimpleValue", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.enter(crate::m0_com_typesafe_config::c164::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0a = rt.enter(crate::m0_com_typesafe_config::c164::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "lastTokenWasSimpleValue", "Z", &s0a)?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "lastTokenWasSimpleValue", &s0a, Value::I(s1i))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", "Ljava/lang/StringBuilder;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 62; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "lastTokenWasSimpleValue", "Z", &s0a)?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m32, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", "Ljava/lang/StringBuilder;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
pc = 52; continue 'run;
}
36 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m32, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", "Ljava/lang/StringBuilder;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "whitespace", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 0i32;
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setLength", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "check", descriptor: "(Lcom/typesafe/config/impl/Token;Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextIsNotASimpleValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextIsASimpleValue", descriptor: "(Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createWhitespaceTokenFromSaver", descriptor: "(Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "whitespace", descriptor: "Ljava/lang/StringBuilder;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "lastTokenWasSimpleValue", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
