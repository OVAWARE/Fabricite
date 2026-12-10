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
rt.put_field("com/typesafe/config/impl/MemoKey", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
s0i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = l1i;
s1i = 41i32;
s2i = 41i32;
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s3a)?.r();
s3i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "hashCode", "()I", &[Value::R(s3a.clone())])?.i();
s2i = s2i.wrapping_add(s3i);
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
31 => {
s0i = l1i;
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/MemoKey"));
if s0i == 0 { pc = 66; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/MemoKey")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s1a)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 25; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
25 => {
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 52; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_some() { pc = 54; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
54 => {
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
66 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("MemoKey("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s1a)?.r();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(","));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/MemoKey", "restrictToChildOrNull", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/MemoKey",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/Path;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "restrictToChildOrNull", descriptor: "Lcom/typesafe/config/impl/Path;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
