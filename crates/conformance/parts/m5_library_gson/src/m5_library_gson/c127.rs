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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JsonElementTypeAdapter$1", "$SwitchMap$com$google$gson$stream$JsonToken", "[I")?.r();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonToken", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 36, 2i32 => 48, _ => 60 }; continue 'run;
}
36 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginArray", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("com/google/gson/JsonArray")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c16::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
48 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginObject", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("com/google/gson/JsonObject")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c22::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = None;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JsonElementTypeAdapter$1", "$SwitchMap$com$google$gson$stream$JsonToken", "[I")?.r();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonToken", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 3i32 => 40, 4i32 => 52, 5i32 => 73, 6i32 => 88, _ => 96 }; continue 'run;
}
40 => {
s0a = rt.new_object("com/google/gson/JsonPrimitive")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c25::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonPrimitive")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/google/gson/internal/LazilyParsedNumber")?;
s3a = s2a.clone(); 
s4a = l3a.clone();
rt.enter(crate::m5_library_gson::c68::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m5_library_gson::c25::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
73 => {
s0a = rt.new_object("com/google/gson/JsonPrimitive")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextBoolean", "()Z", &[Value::R(s2a.clone())])?.i();
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
rt.enter(crate::m5_library_gson::c25::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
88 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextNull", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.get_static("com/google/gson/JsonNull", "INSTANCE", "Lcom/google/gson/JsonNull;")?.r();
return Ok(Value::R(s0a.clone()));
}
96 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unexpected token: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/internal/bind/JsonTreeReader"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/internal/bind/JsonTreeReader")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "nextJsonElement", "()Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.enter(crate::m5_library_gson::c127::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 38; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.enter(crate::m5_library_gson::c127::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = rt.new_object("java/util/ArrayDeque")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayDeque", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
pc = 47; continue 'run;
}
47 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 157; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = None;
l5a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
if s0i == 0 { pc = 70; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 70; continue 'run;
}
70 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.enter(crate::m5_library_gson::c127::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 92; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0i = 1i32;
pc = 93; continue 'run;
}
92 => {
s0i = 0i32;
pc = 93; continue 'run;
}
93 => {
l7i = s0i;
s0a = l6a.clone();
if s0a.is_some() { pc = 108; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.enter(crate::m5_library_gson::c127::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
pc = 108; continue 'run;
}
108 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 127; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonArray")?;
s1a = l6a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "add", "(Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 138; continue 'run;
}
127 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonObject")?;
s1a = l5a.clone();
s2a = l6a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "add", "(Ljava/lang/String;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 138; continue 'run;
}
138 => {
s0i = l7i;
if s0i == 0 { pc = 154; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = l4a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "java/util/Deque", "addLast", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l6a.clone();
l2a = s0a.take();
pc = 154; continue 'run;
}
154 => {
pc = 47; continue 'run;
}
157 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 171; continue 'run; }
pc = 164; continue 'run;
}
164 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endArray", "()V", &[Value::R(s0a.clone())])?;
pc = 175; continue 'run;
}
171 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endObject", "()V", &[Value::R(s0a.clone())])?;
pc = 175; continue 'run;
}
175 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Deque", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 187; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
187 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Deque", "removeLast", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonElement")?;
l2a = s0a.take();
pc = 47; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonNull", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
pc = 255; continue 'run;
}
19 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 81; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonPrimitive", "()Lcom/google/gson/JsonPrimitive;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Ljava/lang/Number;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 78; continue 'run;
}
50 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isBoolean", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsBoolean", "()Z", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Z)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 78; continue 'run;
}
69 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 78; continue 'run;
}
78 => {
pc = 255; continue 'run;
}
81 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 139; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginArray", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonArray", "()Lcom/google/gson/JsonArray;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 101; continue 'run;
}
101 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 131; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonElement")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 101; continue 'run;
}
131 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endArray", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
pc = 255; continue 'run;
}
139 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonObject", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 225; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonObject", "()Lcom/google/gson/JsonObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 164; continue 'run;
}
164 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 217; continue 'run; }
pc = 173; continue 'run;
}
173 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/google/gson/JsonElement")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 164; continue 'run;
}
217 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
pc = 255; continue 'run;
}
225 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Couldn't write "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
255 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.check_cast(s2a.take(), "com/google/gson/JsonElement")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/JsonElementTypeAdapter")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c127::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonElementTypeAdapter", "ADAPTER", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JsonElementTypeAdapter",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryBeginNesting", descriptor: "(Lcom/google/gson/stream/JsonReader;Lcom/google/gson/stream/JsonToken;)Lcom/google/gson/JsonElement;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readTerminal", descriptor: "(Lcom/google/gson/stream/JsonReader;Lcom/google/gson/stream/JsonToken;)Lcom/google/gson/JsonElement;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Lcom/google/gson/JsonElement;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Lcom/google/gson/JsonElement;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ADAPTER", descriptor: "Lcom/google/gson/internal/bind/JsonElementTypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("Lcom/google/gson/TypeAdapter<Lcom/google/gson/JsonElement;>;"), annotations: &[] },
    record: &[],
};
