#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
rt.enter(crate::m5_library_gson::c130::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m8, &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m8, &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
if s0i <= 0 { pc = 39; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 39; continue 'run;
}
39 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
rt.enter(crate::m5_library_gson::c130::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m8, &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m8, &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
if s0i <= 0 { pc = 51; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 51; continue 'run;
}
51 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_DOCUMENT", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m7, &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Iterator"));
if s0i == 0 { pc = 89; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
l2i = s0i;
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Iterator")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 75; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = l2i;
if s0i == 0 { pc = 60; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NAME", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m5_library_gson::c130::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
75 => {
s0i = l2i;
if s0i == 0 { pc = 85; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
pc = 88; continue 'run;
}
85 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
pc = 88; continue 'run;
}
88 => {
return Ok(Value::R(s0a.clone()));
}
89 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
if s0i == 0 { pc = 100; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BEGIN_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
100 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 111; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BEGIN_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
111 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonPrimitive"));
if s0i == 0 { pc = 164; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonPrimitive")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isString", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 134; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "STRING", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
134 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isBoolean", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 145; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BOOLEAN", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
145 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 156; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NUMBER", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
156 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
164 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonNull"));
if s0i == 0 { pc = 175; continue 'run; }
pc = 171; continue 'run;
}
171 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NULL", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
175 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/JsonTreeReader", "SENTINEL_CLOSED", "Ljava/lang/Object;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 192; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("JsonReader is closed"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
192 => {
s0a = rt.new_object("com/google/gson/stream/MalformedJsonException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Custom JsonElement subclass "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not supported"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c219::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s2a)?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
rt.put_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", &s2a, Value::I(s3i))?;
s0a = rt.array_load(&s0a, s1i)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 54; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.enter(crate::m5_library_gson::c130::m27, &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
54 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NAME", "Lcom/google/gson/stream/JsonToken;")?.r();
rt.enter(crate::m5_library_gson::c130::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m7, &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Iterator")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = l1i;
if s2i == 0 { pc = 55; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s2a = Some(rt.intern("<skipped>"));
pc = 57; continue 'run;
}
55 => {
s2a = l4a.clone();
pc = 57; continue 'run;
}
57 => {
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m5_library_gson::c130::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NAME", "Lcom/google/gson/stream/JsonToken;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "END_DOCUMENT", "Lcom/google/gson/stream/JsonToken;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 65; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unexpected "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" when reading a JsonElement."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
65 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m7, &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonElement")?;
l2a = s0a.take();
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "skipValue", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = rt.get_static("com/google/gson/internal/bind/JsonTreeReader$2", "$SwitchMap$com$google$gson$stream$JsonToken", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonToken", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 44, 2i32 => 53, 3i32 => 60, 4i32 => 67, _ => 70 }; continue 'run;
}
44 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.enter(crate::m5_library_gson::c130::m10, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 97; continue 'run;
}
53 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "endArray", "()V", &[Value::R(s0a.clone())])?;
pc = 97; continue 'run;
}
60 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "endObject", "()V", &[Value::R(s0a.clone())])?;
pc = 97; continue 'run;
}
67 => {
pc = 97; continue 'run;
}
70 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m8, &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
if s0i <= 0 { pc = 97; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 97; continue 'run;
}
97 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NAME", "Lcom/google/gson/stream/JsonToken;")?.r();
rt.enter(crate::m5_library_gson::c130::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c130::m7, &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Iterator")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m5_library_gson::c130::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
s3a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/String")?;
rt.enter(crate::m5_library_gson::c25::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m5_library_gson::c130::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 58; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s0a)?.i();
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
l2i = s0i;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/internal/bind/JsonTreeReader", "stack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", "[I", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", "[Ljava/lang/String;", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/String;")?;
rt.put_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", &s0a, Value::R(s1a.clone()))?;
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1i = 36i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 186; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 118; continue 'run; }
pc = 35; continue 'run;
}
35 => {
l3i = l3i.wrapping_add(1i32);
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 180; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Iterator"));
if s0i == 0 { pc = 180; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathIndices", "[I", &s0a)?.r();
s1i = l3i;
s0i = rt.array_load(&s0a, s1i)?.i();
l4i = s0i;
s0i = l1i;
if s0i == 0 { pc = 98; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = l4i;
if s0i <= 0 { pc = 98; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i == s1i { pc = 95; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 98; continue 'run; }
pc = 95; continue 'run;
}
95 => {
l4i = l4i.wrapping_add(-1i32);
pc = 98; continue 'run;
}
98 => {
s0a = l2a.clone();
s1i = 91i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 180; continue 'run;
}
118 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
if s0i == 0 { pc = 180; continue 'run; }
pc = 130; continue 'run;
}
130 => {
l3i = l3i.wrapping_add(1i32);
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stackSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 180; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "stack", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Iterator"));
if s0i == 0 { pc = 180; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0a = l2a.clone();
s1i = 46i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 180; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeReader", "pathNames", "[Ljava/lang/String;", &s1a)?.r();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 180; continue 'run;
}
180 => {
l3i = l3i.wrapping_add(1i32);
pc = 15; continue 'run;
}
186 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.enter(crate::m5_library_gson::c130::m24, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern(" at path "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "getPath", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/JsonTreeReader$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c128::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonTreeReader", "UNREADABLE_READER", Value::R(s0a.clone()))?;
s0a = rt.new_object("java/lang/Object")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonTreeReader", "SENTINEL_CLOSED", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JsonTreeReader",
    super_name: "com/google/gson/stream/JsonReader",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/JsonElement;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginArray", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endArray", descriptor: "()V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginObject", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endObject", descriptor: "()V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()Lcom/google/gson/stream/JsonToken;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peekStack", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "popStack", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "expect", descriptor: "(Lcom/google/gson/stream/JsonToken;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextName", descriptor: "(Z)Ljava/lang/String;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextName", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextBoolean", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextNull", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextDouble", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextLong", descriptor: "()J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextInt", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextJsonElement", descriptor: "()Lcom/google/gson/JsonElement;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "close", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipValue", descriptor: "()V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "promoteNameToValue", descriptor: "()V", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "push", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPath", descriptor: "(Z)Ljava/lang/String;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPath", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPreviousPath", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "locationString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNREADABLE_READER", descriptor: "Ljava/io/Reader;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SENTINEL_CLOSED", descriptor: "Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "stack", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "stackSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "pathNames", descriptor: "[Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "pathIndices", descriptor: "[I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
