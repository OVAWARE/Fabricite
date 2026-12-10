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
rt.enter(crate::m5_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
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
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginObject", "()V", &[Value::R(s0a.clone())])?;
s0a = None;
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 146; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
l5a = s0a.take();
s0i = -1i32;
l6i = s0i;
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { -1769827685i32 => 80, 3355i32 => 64, _ => 93 }; continue 'run;
}
64 => {
s0a = l5a.clone();
s1a = Some(rt.intern("id"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 93; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0i = 0i32;
l6i = s0i;
pc = 93; continue 'run;
}
80 => {
s0a = l5a.clone();
s1a = Some(rt.intern("totalSeconds"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 93; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0i = 1i32;
l6i = s0i;
pc = 93; continue 'run;
}
93 => {
s0i = l6i;
pc = match s0i { 0i32 => 120, 1i32 => 128, _ => 139 }; continue 'run;
}
120 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 143; continue 'run;
}
128 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
l3a = s0a.take();
pc = 143; continue 'run;
}
139 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "skipValue", "()V", &[Value::R(s0a.clone())])?;
pc = 143; continue 'run;
}
143 => {
pc = 8; continue 'run;
}
146 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
if s0a.is_none() { pc = 159; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/time/ZoneId", "of", "(Ljava/lang/String;)Ljava/time/ZoneId;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
159 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 171; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/time/ZoneOffset", "ofTotalSeconds", "(I)Ljava/time/ZoneOffset;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
171 => {
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Missing id or totalSeconds field; at path "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getPreviousPath", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c29::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/time/ZoneOffset"));
if s0i == 0 { pc = 40; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern("totalSeconds"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/time/ZoneOffset")?;
s1i = rt.invoke(Call::Virtual, "java/time/ZoneOffset", "getTotalSeconds", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(J)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
40 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern("id"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/time/ZoneId", "getId", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
pc = 66; continue 'run;
}
66 => {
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$12", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/time/ZoneId;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = rt.check_cast(s2a.take(), "java/time/ZoneId")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$12", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/time/ZoneId;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JavaTimeTypeAdapters$12",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/time/ZoneId;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/time/ZoneId;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/ZoneId;>;"), annotations: &[] },
    record: &[],
};
