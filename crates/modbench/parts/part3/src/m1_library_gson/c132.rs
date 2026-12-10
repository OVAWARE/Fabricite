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
s1a = rt.get_static("com/google/gson/internal/bind/JsonTreeWriter", "UNWRITABLE_WRITER", "Ljava/io/Writer;")?.r();
rt.enter(crate::m1_library_gson::c218::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/JsonNull", "INSTANCE", "Lcom/google/gson/JsonNull;")?.r();
rt.put_field("com/google/gson/internal/bind/JsonTreeWriter", "product", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected one JSON element but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "product", "Lcom/google/gson/JsonElement;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonElement")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 46; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonNull", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "getSerializeNulls", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_library_gson::c132::m2, &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonObject")?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", "Ljava/lang/String;", &s1a)?.r();
s2a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "add", "(Ljava/lang/String;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", &s0a, Value::R(s1a.clone()))?;
pc = 97; continue 'run;
}
46 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 66; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/JsonTreeWriter", "product", &s0a, Value::R(s1a.clone()))?;
pc = 97; continue 'run;
}
66 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_library_gson::c132::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 89; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonArray")?;
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "add", "(Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 97; continue 'run;
}
89 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
97 => {
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/JsonArray")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c16::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
27 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_library_gson::c132::m2, &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/JsonObject")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c22::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
27 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_library_gson::c132::m2, &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s1a = Some(rt.intern("name == null"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 36; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Did not expect a name"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_library_gson::c132::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonObject"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/JsonTreeWriter", "pendingName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Please begin an object before writing a name."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.enter(crate::m1_library_gson::c25::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3i = l1i;
s3a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s3i)])?.r();
rt.enter(crate::m1_library_gson::c25::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.enter(crate::m1_library_gson::c25::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "isLenient", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isNaN", "(F)Z", &[Value::F(s0f)])?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isInfinite", "(F)Z", &[Value::F(s0f)])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("JSON forbids NaN and infinities: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3f = l1f;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(F)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::F(s3f)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3f = l1f;
s3a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s3f)])?.r();
rt.enter(crate::m1_library_gson::c25::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "isLenient", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0d = l1d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0d = l1d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("JSON forbids NaN and infinities: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3d = l1d;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3d = l1d;
s3a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s3d)])?.r();
rt.enter(crate::m1_library_gson::c25::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3j = l1j;
s3a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s3j)])?.r();
rt.enter(crate::m1_library_gson::c25::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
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
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "isLenient", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 62; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0d = l2d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 35; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0d = l2d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("JSON forbids NaN and infinities: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
62 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonPrimitive")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.enter(crate::m1_library_gson::c25::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/JsonNull", "INSTANCE", "Lcom/google/gson/JsonNull;")?.r();
rt.enter(crate::m1_library_gson::c132::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Incomplete document"));
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonTreeWriter", "stack", "Ljava/util/List;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/internal/bind/JsonTreeWriter", "SENTINEL_CLOSED", "Lcom/google/gson/JsonPrimitive;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/JsonTreeWriter$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c131::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonTreeWriter", "UNWRITABLE_WRITER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/JsonPrimitive")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("closed"));
rt.enter(crate::m1_library_gson::c25::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonTreeWriter", "SENTINEL_CLOSED", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JsonTreeWriter",
    super_name: "com/google/gson/stream/JsonWriter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Lcom/google/gson/JsonElement;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()Lcom/google/gson/JsonElement;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lcom/google/gson/JsonElement;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginArray", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endArray", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginObject", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endObject", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Z)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/Boolean;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(F)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(D)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(J)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/Number;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullValue", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "jsonValue", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "flush", descriptor: "()V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "close", descriptor: "()V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNWRITABLE_WRITER", descriptor: "Ljava/io/Writer;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SENTINEL_CLOSED", descriptor: "Lcom/google/gson/JsonPrimitive;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "stack", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/google/gson/JsonElement;>;"), annotations: &[] } }, FieldInfo { name: "pendingName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "product", descriptor: "Lcom/google/gson/JsonElement;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
