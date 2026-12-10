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
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$localDateTimeAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneOffsetAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneIdAdapter", &s0a, Value::R(s1a.clone()))?;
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
let mut l7i: i32 = 0i32;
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
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginObject", "()V", &[Value::R(s0a.clone())])?;
s0a = None;
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 197; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
l6a = s0a.take();
s0i = -1i32;
l7i = s0i;
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { -1019779949i32 => 88, 3744684i32 => 104, 1792749467i32 => 72, _ => 117 }; continue 'run;
}
72 => {
s0a = l6a.clone();
s1a = Some(rt.intern("dateTime"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 117; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = 0i32;
l7i = s0i;
pc = 117; continue 'run;
}
88 => {
s0a = l6a.clone();
s1a = Some(rt.intern("offset"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 117; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0i = 1i32;
l7i = s0i;
pc = 117; continue 'run;
}
104 => {
s0a = l6a.clone();
s1a = Some(rt.intern("zone"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 117; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0i = 2i32;
l7i = s0i;
pc = 117; continue 'run;
}
117 => {
s0i = l7i;
pc = match s0i { 0i32 => 144, 1i32 => 159, 2i32 => 174, _ => 190 }; continue 'run;
}
144 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$localDateTimeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/time/LocalDateTime")?;
l2a = s0a.take();
pc = 194; continue 'run;
}
159 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneOffsetAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/time/ZoneOffset")?;
l3a = s0a.take();
pc = 194; continue 'run;
}
174 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneIdAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/time/ZoneId")?;
l4a = s0a.take();
pc = 194; continue 'run;
}
190 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "skipValue", "()V", &[Value::R(s0a.clone())])?;
pc = 194; continue 'run;
}
194 => {
pc = 11; continue 'run;
}
197 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s1a = Some(rt.intern("dateTime"));
s2a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/time/LocalDateTime")?;
s1a = l3a.clone();
s2a = Some(rt.intern("offset"));
s3a = l1a.clone();
s1a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/time/ZoneOffset")?;
s2a = l4a.clone();
s3a = Some(rt.intern("zone"));
s4a = l1a.clone();
s2a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m7, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s2a = rt.check_cast(s2a.take(), "java/time/ZoneId")?;
s0a = rt.invoke(Call::Static, "java/time/ZonedDateTime", "ofInstant", "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::Void);
}
10 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s1a = Some(rt.intern("dateTime"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$localDateTimeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/time/ZonedDateTime", "toLocalDateTime", "()Ljava/time/LocalDateTime;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern("offset"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneOffsetAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/time/ZonedDateTime", "getOffset", "()Ljava/time/ZoneOffset;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern("zone"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "val$zoneIdAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/time/ZonedDateTime", "getZone", "()Ljava/time/ZoneId;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/time/ZonedDateTime;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = rt.check_cast(s2a.take(), "java/time/ZonedDateTime")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/time/ZonedDateTime;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JavaTimeTypeAdapters$13",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/TypeAdapter;Lcom/google/gson/TypeAdapter;Lcom/google/gson/TypeAdapter;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/time/ZonedDateTime;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/time/ZonedDateTime;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$localDateTimeAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$zoneOffsetAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$zoneIdAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/ZonedDateTime;>;"), annotations: &[] },
    record: &[],
};
