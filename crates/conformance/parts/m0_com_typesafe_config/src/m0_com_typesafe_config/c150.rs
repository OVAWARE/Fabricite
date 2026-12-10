#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
11 => {
s0i = 0i32;
l2i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 39; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(C)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 33; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
33 => {
l2i = l2i.wrapping_add(1i32);
pc = 13; continue 'run;
}
39 => {
s0i = 1i32;
return Ok(Value::I(s0i));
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
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfigObject$RenderComparator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c150::m1, &[Value::R(s0a.clone())]))?.i();
l3i = s0i;
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/SimpleConfigObject$RenderComparator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c150::m1, &[Value::R(s0a.clone())]))?.i();
l4i = s0i;
s0i = l3i;
if s0i == 0 { pc = 40; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = l4i;
if s0i == 0 { pc = 40; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.new_object("java/math/BigInteger")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/math/BigInteger", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = rt.new_object("java/math/BigInteger")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.invoke(Call::Special, "java/math/BigInteger", "<init>", "(Ljava/lang/String;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/math/BigInteger", "compareTo", "(Ljava/math/BigInteger;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
40 => {
s0i = l3i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
46 => {
s0i = l4i;
if s0i == 0 { pc = 53; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
53 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "compareTo", "(Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigObject$RenderComparator", "compare", "(Ljava/lang/String;Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c150::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfigObject$RenderComparator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllDigits", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/String;Ljava/lang/String;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/SimpleConfigObject$1;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Ljava/util/Comparator<Ljava/lang/String;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
