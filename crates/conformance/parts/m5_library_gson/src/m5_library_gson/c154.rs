#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "context", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "delegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "type", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "delegate", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "delegate", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper").and_then(|()| rt.enter(crate::m5_library_gson::c154::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 73; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "context", "Lcom/google/gson/Gson;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m18, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter"));
if s0i != 0 { pc = 52; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l5a.clone();
l3a = s0a.take();
pc = 73; continue 'run;
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "delegate", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s0i = rt.init("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper").and_then(|()| rt.enter(crate::m5_library_gson::c154::m3, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 70; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper", "delegate", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
l3a = s0a.take();
pc = 73; continue 'run;
}
70 => {
s0a = l5a.clone();
l3a = s0a.take();
pc = 73; continue 'run;
}
73 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/internal/bind/SerializationDelegatingTypeAdapter"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/internal/bind/SerializationDelegatingTypeAdapter")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/SerializationDelegatingTypeAdapter", "getSerializationDelegate", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 23; continue 'run; }
pc = 20; continue 'run;
}
20 => {
pc = 28; continue 'run;
}
23 => {
s0a = l1a.clone();
l0a = s0a.take();
pc = 0; continue 'run;
}
28 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter"));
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
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 23; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i != 0 { pc = 18; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/TypeAdapter;Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/Gson;Lcom/google/gson/TypeAdapter<TT;>;Ljava/lang/reflect/Type;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonWriter;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isReflective", descriptor: "(Lcom/google/gson/TypeAdapter;)Z", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/TypeAdapter<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getRuntimeTypeIfMoreSpecific", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "context", descriptor: "Lcom/google/gson/Gson;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "delegate", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] } }, FieldInfo { name: "type", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] },
    record: &[],
};
