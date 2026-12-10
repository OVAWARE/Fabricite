#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/Stack")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/Stack", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/PathBuilder", "keys", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "result", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Adding to PathBuilder after getting result"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c121::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "keys", "Ljava/util/Stack;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c121::m1, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "keys", "Ljava/util/Stack;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l3a.clone();
if s0a.is_none() { pc = 40; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 14; continue 'run;
}
40 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "result", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_some() { pc = 48; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
l1a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "keys", "Ljava/util/Stack;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Stack", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "keys", "Ljava/util/Stack;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "pop", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l1a = s0a.take();
pc = 9; continue 'run;
}
43 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/PathBuilder", "result", &s0a, Value::R(s1a.clone()))?;
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathBuilder", "result", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/PathBuilder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkCanAppend", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendKey", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendPath", descriptor: "(Lcom/typesafe/config/impl/Path;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "result", descriptor: "()Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "keys", descriptor: "Ljava/util/Stack;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Stack<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "result", descriptor: "Lcom/typesafe/config/impl/Path;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
