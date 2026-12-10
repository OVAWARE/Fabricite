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
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Lifecycle", "EXPERIMENTAL", "Lcom/mojang/serialization/Lifecycle;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/Lifecycle", "STABLE", "Lcom/mojang/serialization/Lifecycle;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Lifecycle$Deprecated")?;
s1a = s0a.clone(); 
s2i = l0i;
rt.enter(crate::m5_library_datafixerupper::c139::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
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
s1a = rt.get_static("com/mojang/serialization/Lifecycle", "EXPERIMENTAL", "Lcom/mojang/serialization/Lifecycle;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1a = rt.get_static("com/mojang/serialization/Lifecycle", "EXPERIMENTAL", "Lcom/mojang/serialization/Lifecycle;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.get_static("com/mojang/serialization/Lifecycle", "EXPERIMENTAL", "Lcom/mojang/serialization/Lifecycle;")?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/Lifecycle$Deprecated"));
if s0i == 0 { pc = 53; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/Lifecycle$Deprecated"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/Lifecycle$Deprecated")?;
s0i = rt.get_field("com/mojang/serialization/Lifecycle$Deprecated", "since", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "com/mojang/serialization/Lifecycle$Deprecated")?;
s1i = rt.get_field("com/mojang/serialization/Lifecycle$Deprecated", "since", "I", &s1a)?.i();
if s0i >= s1i { pc = 51; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/serialization/Lifecycle$Deprecated"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = rt.get_static("com/mojang/serialization/Lifecycle", "STABLE", "Lcom/mojang/serialization/Lifecycle;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Lifecycle$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c140::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Lifecycle", "STABLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/serialization/Lifecycle$2")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c136::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/Lifecycle", "EXPERIMENTAL", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Lifecycle",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "experimental", descriptor: "()Lcom/mojang/serialization/Lifecycle;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stable", descriptor: "()Lcom/mojang/serialization/Lifecycle;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deprecated", descriptor: "(I)Lcom/mojang/serialization/Lifecycle;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Lifecycle;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "STABLE", descriptor: "Lcom/mojang/serialization/Lifecycle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "EXPERIMENTAL", descriptor: "Lcom/mojang/serialization/Lifecycle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
