#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = Some(Obj::class("java/lang/Integer"));
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 20; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = Some(Obj::class("java/lang/Float"));
return Ok(Value::R(s0a.clone()));
}
20 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 30; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = Some(Obj::class("java/lang/Byte"));
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 40; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = Some(Obj::class("java/lang/Double"));
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = Some(Obj::class("java/lang/Long"));
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 60; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = Some(Obj::class("java/lang/Character"));
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 70; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = Some(Obj::class("java/lang/Boolean"));
return Ok(Value::R(s0a.clone()));
}
70 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 80; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = Some(Obj::class("java/lang/Short"));
return Ok(Value::R(s0a.clone()));
}
80 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 90; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = Some(Obj::class("java/lang/Void"));
return Ok(Value::R(s0a.clone()));
}
90 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/Primitives",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPrimitive", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWrapperType", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Ljava/lang/Class;)Ljava/lang/Class;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Ljava/lang/Class<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/lang/Class;)Ljava/lang/Class;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Ljava/lang/Class<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
