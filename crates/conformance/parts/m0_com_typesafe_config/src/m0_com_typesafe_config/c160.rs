#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/SubstitutionExpression", "path", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/typesafe/config/impl/SubstitutionExpression", "optional", &s0a, Value::I(s1i))?;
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
s0a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = rt.new_object("com/typesafe/config/impl/SubstitutionExpression")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s3a)?.i();
rt.enter(crate::m0_com_typesafe_config::c160::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s1a = Some(rt.intern("${"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s1a)?.i();
if s1i == 0 { pc = 24; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s1a = Some(rt.intern("?"));
pc = 26; continue 'run;
}
24 => {
s1a = Some(rt.intern(""));
pc = 26; continue 'run;
}
26 => {
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SubstitutionExpression"));
if s0i == 0 { pc = 43; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SubstitutionExpression")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s1a)?.i();
if s0i != s1i { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = 1i32;
pc = 42; continue 'run;
}
41 => {
s0i = 0i32;
pc = 42; continue 'run;
}
42 => {
return Ok(Value::I(s0i));
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "path", "Lcom/typesafe/config/impl/Path;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SubstitutionExpression", "optional", "Z", &s2a)?.i();
if s2i == 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s2i = 1i32;
pc = 29; continue 'run;
}
28 => {
s2i = 0i32;
pc = 29; continue 'run;
}
29 => {
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SubstitutionExpression",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/Path;Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "()Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "optional", descriptor: "()Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "changePath", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/SubstitutionExpression;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "path", descriptor: "Lcom/typesafe/config/impl/Path;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "optional", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
