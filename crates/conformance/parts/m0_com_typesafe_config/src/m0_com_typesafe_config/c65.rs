#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "LOADS", "Ljava/lang/String;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "SUBSTITUTIONS", "Ljava/lang/String;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = Some(rt.intern("config.trace"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 48; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
48 => {
s0a = l1a.clone();
s1a = Some(rt.intern(","));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 64; continue 'run;
}
64 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 170; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "LOADS", "Ljava/lang/String;")?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 105; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "LOADS", "Ljava/lang/String;")?.r();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 164; continue 'run;
}
105 => {
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "SUBSTITUTIONS", "Ljava/lang/String;")?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 133; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "SUBSTITUTIONS", "Ljava/lang/String;")?.r();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 164; continue 'run;
}
133 => {
s0a = rt.get_static("java/lang/System", "err", "Ljava/io/PrintStream;")?.r();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("config.trace property contains unknown trace topic '"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("'"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 164; continue 'run;
}
164 => {
l5i = l5i.wrapping_add(1i32);
pc = 64; continue 'run;
}
170 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "traceLoadsEnabled", "Z")?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "traceSubstitutionsEnabled", "Z")?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("loads"));
rt.put_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "LOADS", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("substitutions"));
rt.put_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "SUBSTITUTIONS", Value::R(s0a.clone()))?;
s0a = rt.init("com/typesafe/config/impl/ConfigImpl$DebugHolder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c65::m1, &[]))?.r();
rt.put_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "diagnostics", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "diagnostics", "Ljava/util/Map;")?.r();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "LOADS", "Ljava/lang/String;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
rt.put_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "traceLoadsEnabled", Value::I(s0i))?;
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "diagnostics", "Ljava/util/Map;")?.r();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "SUBSTITUTIONS", "Ljava/lang/String;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
rt.put_static("com/typesafe/config/impl/ConfigImpl$DebugHolder", "traceSubstitutionsEnabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigImpl$DebugHolder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadDiagnostics", descriptor: "()Ljava/util/Map;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "traceLoadsEnabled", descriptor: "()Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "traceSubstitutionsEnabled", descriptor: "()Z", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "LOADS", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "SUBSTITUTIONS", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "diagnostics", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Map<Ljava/lang/String;Ljava/lang/Boolean;>;"), annotations: &[] } }, FieldInfo { name: "traceLoadsEnabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "traceSubstitutionsEnabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
