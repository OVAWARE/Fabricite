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
rt.enter(crate::m1_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NULL", "Lcom/google/gson/stream/JsonToken;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextNull", "()V", &[Value::R(s0a.clone())])?;
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/util/StringTokenizer")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = Some(rt.intern("_"));
rt.invoke(Call::Special, "java/util/StringTokenizer", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
s0a = None;
l6a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "nextToken", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 54; continue 'run;
}
54 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "nextToken", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 67; continue 'run;
}
67 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 80; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/StringTokenizer", "nextToken", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 80; continue 'run;
}
80 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 100; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 100; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = rt.new_object("java/util/Locale")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.invoke(Call::Special, "java/util/Locale", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
100 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 117; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = rt.new_object("java/util/Locale")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l5a.clone();
rt.invoke(Call::Special, "java/util/Locale", "<init>", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
117 => {
s0a = rt.new_object("java/util/Locale")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l5a.clone();
s4a = l6a.clone();
rt.invoke(Call::Special, "java/util/Locale", "<init>", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
if s1a.is_some() { pc = 9; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s1a = None;
pc = 13; continue 'run;
}
9 => {
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/Locale", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
pc = 13; continue 'run;
}
13 => {
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$28", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Locale;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/util/Locale")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$28", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Locale;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TypeAdapters$28",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Locale;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Locale;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/Locale;>;"), annotations: &[] },
    record: &[],
};
